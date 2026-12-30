//! `sherpa-firecrackerd`: host daemon that owns jailed Firecracker microVMs and their console PTYs.

use std::collections::HashMap;
use std::fs::{self, Permissions};
use std::future::Future;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use nix::sys::signal::{Signal, kill};
use nix::unistd::{Gid, Group, Pid, Uid, chown};
use shared::konst::{FIRECRACKER_DAEMON_SOCKET, MTU_JUMBO_NET, SHERPA_USERNAME};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;
use tokio::time;
use tracing::instrument;

use crate::api::{BootSource, Drive, FirecrackerApi, MachineConfig, NetworkInterface};
use crate::console::{ConsoleRelay, dup_stdio};
use crate::jailer::{
    DEFAULT_UID_BASE, DEFAULT_UID_SPAN, JAIL_CONFIG_ISO_REL, JAIL_KERNEL_REL, JAIL_ROOTFS_REL,
    JailLayout, UidPool, jailer_args,
};
use crate::protocol::{
    DaemonRequest, DaemonResponse, ErrorCode, MicroVmInfo, MicroVmInterface, MicroVmSpec,
    MicroVmState, StopOutcome,
};

const DAEMON_SOCKET_MODE: u32 = 0o660;
const API_SOCKET_WAIT_MS: u64 = 50;
const API_SOCKET_TIMEOUT_SECS: u64 = 10;
const STOP_POLL_MS: u64 = 100;
const JAIL_ROOT_MODE: u32 = 0o700;

/// Configuration for running `sherpa-firecrackerd`.
#[derive(Clone, Debug)]
pub struct DaemonConfig {
    pub socket_path: PathBuf,
    pub socket_group: Option<String>,
    pub firecracker_bin: PathBuf,
    pub jailer_bin: PathBuf,
    pub chroot_base_dir: PathBuf,
    pub state_dir: PathBuf,
    pub uid_base: u32,
    pub uid_span: u32,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            socket_path: PathBuf::from(FIRECRACKER_DAEMON_SOCKET),
            socket_group: Some(SHERPA_USERNAME.to_owned()),
            firecracker_bin: PathBuf::from("/usr/local/bin/firecracker"),
            jailer_bin: PathBuf::from("/usr/local/bin/jailer"),
            chroot_base_dir: PathBuf::from("/opt/sherpa/jailer"),
            state_dir: PathBuf::from("/opt/sherpa/firecracker/state"),
            uid_base: DEFAULT_UID_BASE,
            uid_span: DEFAULT_UID_SPAN,
        }
    }
}

/// Handle to a running microVM held by the daemon.
pub struct RunningVm {
    pub pid: Option<u32>,
    pub uid: u32,
    pub api_socket: PathBuf,
    pub layout: JailLayout,
    pub child: Option<Child>,
    pub console: Option<ConsoleRelay>,
}

/// Runtime operations that launch, stop and clean up a Firecracker microVM.
///
/// Abstracted behind a trait so daemon protocol and lifecycle transitions can be tested without
/// KVM, `jailer` or root privileges.
pub trait RuntimeBackend: Send + Sync + 'static {
    /// Start a jailed microVM from `spec` using isolated `uid`.
    fn launch(
        &self,
        spec: &MicroVmSpec,
        uid: u32,
    ) -> impl Future<Output = Result<RunningVm>> + Send;

    /// Request graceful shutdown via Firecracker's `SendCtrlAltDel` action.
    fn request_shutdown(&self, vm: &RunningVm) -> impl Future<Output = Result<()>> + Send;

    /// Check whether the microVM process is still alive.
    fn is_alive(&self, vm: &mut RunningVm) -> bool;

    /// Force-kill the microVM process if still running.
    fn force_kill(&self, vm: &mut RunningVm) -> impl Future<Output = Result<()>> + Send;

    /// Tear down host TAPs, console relay and chroot directory after the microVM exits.
    fn cleanup(&self, spec: &MicroVmSpec, vm: RunningVm) -> impl Future<Output = ()> + Send;
}

/// Production runtime using Firecracker's `jailer`, host TAPs and PTY console relays.
#[derive(Clone, Debug)]
pub struct JailerRuntime {
    firecracker_bin: PathBuf,
    jailer_bin: PathBuf,
    chroot_base_dir: PathBuf,
}

struct ManagedVm {
    spec: MicroVmSpec,
    state: MicroVmState,
    running: Option<RunningVm>,
}

struct DaemonInner {
    vms: HashMap<String, ManagedVm>,
    uids: UidPool,
}

/// Core daemon state serving `sherpad` requests over a UNIX socket.
pub struct Daemon<R: RuntimeBackend> {
    config: DaemonConfig,
    runtime: Arc<R>,
    inner: Arc<Mutex<DaemonInner>>,
}

impl JailerRuntime {
    /// Create a production jailer runtime from `config`.
    #[must_use]
    pub fn new(config: &DaemonConfig) -> Self {
        Self {
            firecracker_bin: config.firecracker_bin.clone(),
            jailer_bin: config.jailer_bin.clone(),
            chroot_base_dir: config.chroot_base_dir.clone(),
        }
    }
}

impl RuntimeBackend for JailerRuntime {
    async fn launch(&self, spec: &MicroVmSpec, uid: u32) -> Result<RunningVm> {
        let layout = JailLayout::new(&self.chroot_base_dir, &self.firecracker_bin, &spec.id)?;
        prepare_jail_root(&layout, spec, uid)?;

        let mut created_taps: Vec<String> = Vec::new();
        for iface in &spec.interfaces {
            if let Err(error) = setup_interface(iface, uid).await {
                rollback_taps_and_jail(&layout, &created_taps).await;
                return Err(error);
            }
            created_taps.push(iface.host_tap.clone());
        }

        let (console, slave) =
            match ConsoleRelay::spawn(spec.console_socket.clone(), spec.console_group.as_deref()) {
                Ok(pair) => pair,
                Err(error) => {
                    rollback_taps_and_jail(&layout, &created_taps).await;
                    return Err(error);
                }
            };

        let args = jailer_args(&layout, &self.firecracker_bin, uid, uid);
        let stdin = dup_stdio(&slave)?;
        let stdout = dup_stdio(&slave)?;
        let stderr = dup_stdio(&slave)?;
        drop(slave);

        let mut child = Some(
            match Command::new(&self.jailer_bin)
                .args(&args)
                .stdin(stdin)
                .stdout(stdout)
                .stderr(stderr)
                .spawn()
            {
                Ok(child) => child,
                Err(error) => {
                    console.stop();
                    rollback_taps_and_jail(&layout, &created_taps).await;
                    return Err(error).with_context(|| {
                        format!("Failed to spawn jailer {}", self.jailer_bin.display())
                    });
                }
            },
        );

        let pid = match wait_for_socket(&layout, &mut child).await {
            Ok(pid) => pid,
            Err(error) => {
                kill_process(None, &mut child).await;
                console.stop();
                rollback_taps_and_jail(&layout, &created_taps).await;
                return Err(error);
            }
        };

        let api = FirecrackerApi::new(&layout.host_api_socket);
        if let Err(error) = configure_and_start_firecracker(&api, spec).await {
            kill_process(pid, &mut child).await;
            console.stop();
            rollback_taps_and_jail(&layout, &created_taps).await;
            return Err(error);
        }

        Ok(RunningVm {
            pid,
            uid,
            api_socket: layout.host_api_socket.clone(),
            layout,
            child,
            console: Some(console),
        })
    }

    async fn request_shutdown(&self, vm: &RunningVm) -> Result<()> {
        FirecrackerApi::new(&vm.api_socket)
            .put_action("SendCtrlAltDel")
            .await
    }

    fn is_alive(&self, vm: &mut RunningVm) -> bool {
        if let Some(child) = vm.child.as_mut()
            && matches!(child.try_wait(), Ok(Some(_)))
        {
            vm.child = None;
        }
        if let Some(pid) = vm.pid {
            pid_is_alive(pid)
        } else {
            vm.child
                .as_mut()
                .is_some_and(|child| matches!(child.try_wait(), Ok(None)))
        }
    }

    async fn force_kill(&self, vm: &mut RunningVm) -> Result<()> {
        kill_process(vm.pid, &mut vm.child).await;
        Ok(())
    }

    async fn cleanup(&self, spec: &MicroVmSpec, vm: RunningVm) {
        if let Some(console) = vm.console {
            console.stop();
        }
        for iface in &spec.interfaces {
            let _ = network::delete_interface(&iface.host_tap).await;
        }
        cleanup_jail_dir(&vm.layout);
    }
}

async fn rollback_taps_and_jail(layout: &JailLayout, taps: &[String]) {
    for tap in taps {
        let _ = network::delete_interface(tap).await;
    }
    cleanup_jail_dir(layout);
}

async fn setup_interface(iface: &MicroVmInterface, uid: u32) -> Result<()> {
    let mtu = u32::from(if iface.bridge.is_some() {
        iface.mtu
    } else {
        MTU_JUMBO_NET
    });
    network::create_tap(&iface.host_tap, &iface.host_alias, mtu, Some((uid, uid))).await?;
    if let Some(bridge) = &iface.bridge
        && let Err(error) = network::enslave_to_bridge(&iface.host_tap, bridge).await
    {
        let _ = network::delete_interface(&iface.host_tap).await;
        return Err(error);
    }
    Ok(())
}

fn prepare_jail_root(layout: &JailLayout, spec: &MicroVmSpec, uid: u32) -> Result<()> {
    cleanup_jail_dir(layout);
    fs::create_dir_all(&layout.jail_root)
        .with_context(|| format!("Failed to create jail root {}", layout.jail_root.display()))?;
    fs::create_dir_all(layout.jail_root.join("run")).with_context(|| {
        format!(
            "Failed to create jail run dir in {}",
            layout.jail_root.display()
        )
    })?;

    let user_id = Uid::from_raw(uid);
    let group_id = Gid::from_raw(uid);

    stage_file(
        &spec.kernel_path,
        &layout.host_kernel,
        true,
        user_id,
        group_id,
    )?;
    stage_file(
        &spec.rootfs_path,
        &layout.host_rootfs,
        false,
        user_id,
        group_id,
    )?;
    if let Some(iso) = &spec.config_iso_path {
        stage_file(iso, &layout.host_config_iso, true, user_id, group_id)?;
    }

    fs::set_permissions(&layout.jail_root, Permissions::from_mode(JAIL_ROOT_MODE)).with_context(
        || {
            format!(
                "Failed to set permissions on {}",
                layout.jail_root.display()
            )
        },
    )?;
    chown(&layout.jail_root, Some(user_id), Some(group_id))
        .with_context(|| format!("Failed to chown {}", layout.jail_root.display()))?;
    chown(&layout.jail_root.join("run"), Some(user_id), Some(group_id)).with_context(|| {
        format!(
            "Failed to chown jail run dir in {}",
            layout.jail_root.display()
        )
    })?;
    Ok(())
}

fn stage_file(src: &Path, dst: &Path, read_only: bool, uid: Uid, gid: Gid) -> Result<()> {
    if read_only {
        fs::copy(src, dst).with_context(|| {
            format!(
                "Failed to copy {} into jail {}",
                src.display(),
                dst.display()
            )
        })?;
        fs::set_permissions(dst, Permissions::from_mode(0o400))
            .with_context(|| format!("Failed to set read-only mode on {}", dst.display()))?;
    } else if fs::hard_link(src, dst).is_err() {
        fs::copy(src, dst).with_context(|| {
            format!(
                "Failed to stage writable rootfs {} into jail",
                src.display()
            )
        })?;
        fs::set_permissions(dst, Permissions::from_mode(0o600))
            .with_context(|| format!("Failed to set mode on {}", dst.display()))?;
    }
    chown(dst, Some(uid), Some(gid))
        .with_context(|| format!("Failed to chown jailed file {}", dst.display()))?;
    Ok(())
}

fn cleanup_jail_dir(layout: &JailLayout) {
    if let Some(dir) = layout.instance_dir() {
        let _ = fs::remove_dir_all(dir);
    }
}

async fn wait_for_socket(layout: &JailLayout, child: &mut Option<Child>) -> Result<Option<u32>> {
    let deadline = Instant::now() + Duration::from_secs(API_SOCKET_TIMEOUT_SECS);
    loop {
        if let Some(proc) = child.as_mut()
            && let Some(status) = proc.try_wait().context("Failed to poll jailer child")?
        {
            *child = None;
            if !status.success() {
                bail!("Firecracker jailer exited before creating API socket: {status}");
            }
        }
        if layout.host_api_socket.exists() {
            let pid = read_jailer_pid(layout).or_else(|| child.as_ref().and_then(Child::id));
            return Ok(pid);
        }
        if Instant::now() >= deadline {
            bail!(
                "Timed out waiting for Firecracker API socket {}",
                layout.host_api_socket.display()
            );
        }
        time::sleep(Duration::from_millis(API_SOCKET_WAIT_MS)).await;
    }
}

fn read_jailer_pid(layout: &JailLayout) -> Option<u32> {
    fs::read_to_string(layout.jail_root.join("firecracker.pid"))
        .ok()?
        .trim()
        .parse::<u32>()
        .ok()
}

fn pid_is_alive(pid: u32) -> bool {
    let Ok(raw_pid) = i32::try_from(pid) else {
        return false;
    };
    if kill(Pid::from_raw(raw_pid), None).is_err() {
        return false;
    }
    if let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat"))
        && let Some((_, rest)) = stat.rsplit_once(')')
        && rest.trim_start().starts_with('Z')
    {
        return false;
    }
    true
}

async fn kill_process(pid: Option<u32>, child: &mut Option<Child>) {
    if let Some(pid) = pid
        && let Ok(raw_pid) = i32::try_from(pid)
    {
        let _ = kill(Pid::from_raw(raw_pid), Signal::SIGKILL);
        let deadline = Instant::now() + Duration::from_secs(2);
        while pid_is_alive(pid) && Instant::now() < deadline {
            time::sleep(Duration::from_millis(API_SOCKET_WAIT_MS)).await;
        }
    }
    if let Some(mut proc) = child.take() {
        let _ = proc.kill().await;
        let _ = proc.wait().await;
    }
}

async fn configure_and_start_firecracker(api: &FirecrackerApi, spec: &MicroVmSpec) -> Result<()> {
    api.put_machine_config(&MachineConfig {
        vcpu_count: spec.vcpu_count,
        mem_size_mib: spec.mem_size_mib,
        smt: false,
    })
    .await?;
    api.put_boot_source(&BootSource {
        kernel_image_path: format!("/{JAIL_KERNEL_REL}"),
        boot_args: spec.boot_args.clone(),
    })
    .await?;
    api.put_drive(&Drive {
        drive_id: "rootfs".to_owned(),
        path_on_host: format!("/{JAIL_ROOTFS_REL}"),
        is_root_device: true,
        is_read_only: false,
    })
    .await?;
    if spec.config_iso_path.is_some() {
        api.put_drive(&Drive {
            drive_id: "cidata".to_owned(),
            path_on_host: format!("/{JAIL_CONFIG_ISO_REL}"),
            is_root_device: false,
            is_read_only: true,
        })
        .await?;
    }
    for iface in &spec.interfaces {
        api.put_network_interface(&NetworkInterface {
            iface_id: iface.iface_id.clone(),
            host_dev_name: iface.host_tap.clone(),
            guest_mac: iface.guest_mac.clone(),
        })
        .await?;
    }
    api.put_action("InstanceStart").await
}

impl ManagedVm {
    fn info(&self) -> MicroVmInfo {
        MicroVmInfo {
            id: self.spec.id.clone(),
            lab_id: self.spec.lab_id.clone(),
            node_name: self.spec.node_name.clone(),
            state: self.state,
            mem_size_mib: self.spec.mem_size_mib,
            vcpu_count: self.spec.vcpu_count,
            pid: self.running.as_ref().and_then(|vm| vm.pid),
            uid: self.running.as_ref().map(|vm| vm.uid),
            console_socket: self.spec.console_socket.clone(),
        }
    }
}

impl<R: RuntimeBackend> Daemon<R> {
    /// Create a daemon instance and load any persisted stopped microVM specs from `state_dir`.
    ///
    /// # Errors
    ///
    /// Fails when `state_dir` cannot be created or read.
    #[instrument(level = "debug", skip(runtime), fields(state_dir = %config.state_dir.display()))]
    pub fn new(config: DaemonConfig, runtime: R) -> Result<Self> {
        fs::create_dir_all(&config.state_dir).with_context(|| {
            format!("Failed to create state dir {}", config.state_dir.display())
        })?;
        let mut vms = HashMap::new();
        for entry in fs::read_dir(&config.state_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "json")
                && let Ok(text) = fs::read_to_string(&path)
                && let Ok(spec) = serde_json::from_str::<MicroVmSpec>(&text)
            {
                vms.insert(
                    spec.id.clone(),
                    ManagedVm {
                        spec,
                        state: MicroVmState::Stopped,
                        running: None,
                    },
                );
            }
        }
        Ok(Self {
            inner: Arc::new(Mutex::new(DaemonInner {
                vms,
                uids: UidPool::new(config.uid_base, config.uid_span),
            })),
            config,
            runtime: Arc::new(runtime),
        })
    }

    /// Handle a single decoded request and return its response.
    #[instrument(level = "debug", skip(self, request))]
    pub async fn handle_request(&self, request: DaemonRequest) -> DaemonResponse {
        match request {
            DaemonRequest::Ping => DaemonResponse::Pong {
                version: env!("CARGO_PKG_VERSION").to_owned(),
            },
            DaemonRequest::Start { spec } => self.handle_start(*spec).await,
            DaemonRequest::Stop {
                id,
                timeout_secs,
                force,
            } => self.handle_stop(&id, timeout_secs, force).await,
            DaemonRequest::Destroy { id } => self.handle_destroy(&id).await,
            DaemonRequest::Inspect { id } => self.handle_inspect(&id).await,
            DaemonRequest::List => self.handle_list().await,
        }
    }

    async fn handle_start(&self, spec: MicroVmSpec) -> DaemonResponse {
        let uid = {
            let mut inner = self.inner.lock().await;
            if let Some(existing) = inner.vms.get_mut(&spec.id) {
                if let Some(running) = existing.running.as_mut()
                    && self.runtime.is_alive(running)
                {
                    return DaemonResponse::Error {
                        code: ErrorCode::AlreadyExists,
                        message: spec.id,
                    };
                }
                if let Some(stale) = existing.running.take() {
                    let uid = stale.uid;
                    self.runtime.cleanup(&existing.spec, stale).await;
                    inner.uids.release(uid);
                }
            }
            match inner.uids.allocate() {
                Ok(uid) => uid,
                Err(error) => {
                    return DaemonResponse::Error {
                        code: ErrorCode::Internal,
                        message: format!("{error:#}"),
                    };
                }
            }
        };

        let running = match self.runtime.launch(&spec, uid).await {
            Ok(running) => running,
            Err(error) => {
                self.inner.lock().await.uids.release(uid);
                return DaemonResponse::Error {
                    code: ErrorCode::Internal,
                    message: format!("{error:#}"),
                };
            }
        };

        if let Err(error) = persist_spec(&self.config.state_dir, &spec) {
            tracing::warn!(id = %spec.id, %error, "Failed to persist microVM spec");
        }

        let managed = ManagedVm {
            spec: spec.clone(),
            state: MicroVmState::Running,
            running: Some(running),
        };
        let info = managed.info();
        self.inner.lock().await.vms.insert(spec.id, managed);
        DaemonResponse::Started { info }
    }

    async fn handle_stop(&self, id: &str, timeout_secs: u64, force: bool) -> DaemonResponse {
        let (spec, mut running) = {
            let mut inner = self.inner.lock().await;
            let Some(managed) = inner.vms.get_mut(id) else {
                return DaemonResponse::Error {
                    code: ErrorCode::NotFound,
                    message: id.to_owned(),
                };
            };
            let Some(mut running) = managed.running.take() else {
                managed.state = MicroVmState::Stopped;
                return DaemonResponse::Stopped {
                    outcome: StopOutcome::AlreadyStopped,
                };
            };
            if !self.runtime.is_alive(&mut running) {
                let uid = running.uid;
                let spec = managed.spec.clone();
                managed.state = MicroVmState::Stopped;
                self.runtime.cleanup(&spec, running).await;
                inner.uids.release(uid);
                return DaemonResponse::Stopped {
                    outcome: StopOutcome::AlreadyStopped,
                };
            }
            (managed.spec.clone(), running)
        };

        let outcome = if force {
            let _ = self.runtime.force_kill(&mut running).await;
            StopOutcome::Forced
        } else if self.runtime.request_shutdown(&running).await.is_ok() {
            let deadline = Instant::now() + Duration::from_secs(timeout_secs);
            let mut graceful = false;
            while Instant::now() < deadline {
                if !self.runtime.is_alive(&mut running) {
                    graceful = true;
                    break;
                }
                time::sleep(Duration::from_millis(STOP_POLL_MS)).await;
            }
            if graceful {
                StopOutcome::Graceful
            } else {
                let _ = self.runtime.force_kill(&mut running).await;
                StopOutcome::ForcedAfterTimeout
            }
        } else {
            let _ = self.runtime.force_kill(&mut running).await;
            StopOutcome::Forced
        };

        let uid = running.uid;
        self.runtime.cleanup(&spec, running).await;
        let mut inner = self.inner.lock().await;
        inner.uids.release(uid);
        if let Some(managed) = inner.vms.get_mut(id) {
            managed.state = MicroVmState::Stopped;
        }
        DaemonResponse::Stopped { outcome }
    }

    async fn handle_destroy(&self, id: &str) -> DaemonResponse {
        let removed = {
            let mut inner = self.inner.lock().await;
            inner.vms.remove(id)
        };
        let Some(mut managed) = removed else {
            remove_persisted_spec(&self.config.state_dir, id);
            return DaemonResponse::Destroyed { removed: false };
        };
        if let Some(mut running) = managed.running.take() {
            let uid = running.uid;
            let _ = self.runtime.force_kill(&mut running).await;
            self.runtime.cleanup(&managed.spec, running).await;
            self.inner.lock().await.uids.release(uid);
        }
        remove_persisted_spec(&self.config.state_dir, id);
        DaemonResponse::Destroyed { removed: true }
    }

    async fn handle_inspect(&self, id: &str) -> DaemonResponse {
        let mut inner = self.inner.lock().await;
        self.refresh_states_locked(&mut inner).await;
        DaemonResponse::Inspected {
            info: inner.vms.get(id).map(ManagedVm::info),
        }
    }

    async fn handle_list(&self) -> DaemonResponse {
        let mut inner = self.inner.lock().await;
        self.refresh_states_locked(&mut inner).await;
        let mut vms: Vec<MicroVmInfo> = inner.vms.values().map(ManagedVm::info).collect();
        vms.sort_by(|a, b| a.id.cmp(&b.id));
        DaemonResponse::Listed { vms }
    }

    async fn refresh_states_locked(&self, inner: &mut DaemonInner) {
        let mut exited = Vec::new();
        for (id, managed) in &mut inner.vms {
            if let Some(running) = managed.running.as_mut()
                && !self.runtime.is_alive(running)
            {
                exited.push(id.clone());
            }
        }
        for id in exited {
            if let Some(managed) = inner.vms.get_mut(&id)
                && let Some(running) = managed.running.take()
            {
                let uid = running.uid;
                let spec = managed.spec.clone();
                managed.state = MicroVmState::Crashed;
                self.runtime.cleanup(&spec, running).await;
                inner.uids.release(uid);
            }
        }
    }
}

/// Bind the daemon UNIX socket and serve requests until `shutdown` resolves.
///
/// # Errors
///
/// Fails when the socket directory cannot be created, the socket cannot be bound, or permissions
/// cannot be set.
#[instrument(skip(daemon, shutdown), fields(socket = %daemon.config.socket_path.display()))]
pub async fn serve<R: RuntimeBackend>(
    daemon: Arc<Daemon<R>>,
    shutdown: impl Future<Output = ()>,
) -> Result<()> {
    let socket_path = &daemon.config.socket_path;
    if let Some(parent) = socket_path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create socket dir {}", parent.display()))?;
    }
    match fs::remove_file(socket_path) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => {
            return Err(error)
                .with_context(|| format!("Failed to remove stale {}", socket_path.display()));
        }
    }

    let listener = UnixListener::bind(socket_path)
        .with_context(|| format!("Failed to bind {}", socket_path.display()))?;
    if let Some(group_name) = daemon.config.socket_group.as_deref()
        && let Some(group) = Group::from_name(group_name)
            .with_context(|| format!("Failed to look up socket group '{group_name}'"))?
    {
        let _ = chown(socket_path, None, Some(group.gid));
    }
    fs::set_permissions(socket_path, Permissions::from_mode(DAEMON_SOCKET_MODE))
        .with_context(|| format!("Failed to set mode on {}", socket_path.display()))?;

    tracing::info!(socket = %socket_path.display(), "sherpa-firecrackerd listening");
    tokio::pin!(shutdown);
    loop {
        tokio::select! {
            () = &mut shutdown => {
                tracing::info!("sherpa-firecrackerd shutting down");
                break;
            }
            accepted = listener.accept() => match accepted {
                Ok((stream, _)) => {
                    let daemon = Arc::clone(&daemon);
                    tokio::spawn(async move {
                        if let Err(error) = handle_connection(stream, &daemon).await {
                            tracing::debug!(%error, "sherpa-firecrackerd client connection ended with error");
                        }
                    });
                }
                Err(error) => {
                    tracing::warn!(%error, "Failed to accept sherpa-firecrackerd client connection");
                }
            }
        }
    }
    let _ = fs::remove_file(socket_path);
    Ok(())
}

async fn handle_connection<R: RuntimeBackend>(
    stream: UnixStream,
    daemon: &Daemon<R>,
) -> Result<()> {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();
    let read = reader.read_line(&mut line).await?;
    if read == 0 {
        return Ok(());
    }
    let response = match serde_json::from_str::<DaemonRequest>(&line) {
        Ok(request) => daemon.handle_request(request).await,
        Err(error) => DaemonResponse::Error {
            code: ErrorCode::InvalidRequest,
            message: error.to_string(),
        },
    };
    let mut encoded = serde_json::to_vec(&response)?;
    encoded.push(b'\n');
    write_half.write_all(&encoded).await?;
    write_half.flush().await?;
    Ok(())
}

fn spec_path(state_dir: &Path, id: &str) -> PathBuf {
    state_dir.join(format!("{id}.json"))
}

fn persist_spec(state_dir: &Path, spec: &MicroVmSpec) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(spec)?;
    fs::write(spec_path(state_dir, &spec.id), bytes)?;
    Ok(())
}

fn remove_persisted_spec(state_dir: &Path, id: &str) {
    let _ = fs::remove_file(spec_path(state_dir, id));
}

#[cfg(test)]
mod tests {
    use std::future;
    use std::sync::atomic::{AtomicBool, Ordering};

    use tempfile::tempdir;
    use tokio::sync::oneshot;

    use super::*;
    use crate::client::FirecrackerClient;

    struct FakeRuntime {
        alive: Arc<AtomicBool>,
        graceful_shutdown: bool,
    }

    impl RuntimeBackend for FakeRuntime {
        fn launch(
            &self,
            spec: &MicroVmSpec,
            uid: u32,
        ) -> impl Future<Output = Result<RunningVm>> + Send {
            self.alive.store(true, Ordering::SeqCst);
            let result = JailLayout::new(
                Path::new("/tmp/fake-jailer"),
                Path::new("/usr/local/bin/firecracker"),
                &spec.id,
            )
            .map(|layout| RunningVm {
                pid: Some(4242),
                uid,
                api_socket: layout.host_api_socket.clone(),
                layout,
                child: None,
                console: None,
            });
            future::ready(result)
        }

        fn request_shutdown(&self, _vm: &RunningVm) -> impl Future<Output = Result<()>> + Send {
            if self.graceful_shutdown {
                self.alive.store(false, Ordering::SeqCst);
            }
            future::ready(Ok(()))
        }

        fn is_alive(&self, _vm: &mut RunningVm) -> bool {
            self.alive.load(Ordering::SeqCst)
        }

        fn force_kill(&self, _vm: &mut RunningVm) -> impl Future<Output = Result<()>> + Send {
            self.alive.store(false, Ordering::SeqCst);
            future::ready(Ok(()))
        }

        fn cleanup(&self, _spec: &MicroVmSpec, _vm: RunningVm) -> impl Future<Output = ()> + Send {
            future::ready(())
        }
    }

    fn test_spec(dir: &Path) -> MicroVmSpec {
        MicroVmSpec {
            id: "agent1-abcd1234".to_owned(),
            lab_id: "abcd1234".to_owned(),
            node_name: "agent1".to_owned(),
            vcpu_count: 2,
            mem_size_mib: 1024,
            kernel_path: dir.join("vmlinux"),
            boot_args: "console=ttyS0 reboot=k panic=1 root=/dev/vda rw".to_owned(),
            rootfs_path: dir.join("agent1-abcd1234-rootfs.ext4"),
            config_iso_path: None,
            interfaces: Vec::new(),
            console_socket: dir.join("1.serial"),
            console_group: None,
        }
    }

    #[tokio::test]
    async fn micro_vm_009_serves_start_inspect_list_stop_and_destroy_over_uds() {
        let dir = tempdir().unwrap();
        let socket = dir.path().join("firecrackerd.sock");
        let config = DaemonConfig {
            socket_path: socket.clone(),
            socket_group: None,
            state_dir: dir.path().join("state"),
            ..DaemonConfig::default()
        };
        let runtime = FakeRuntime {
            alive: Arc::new(AtomicBool::new(false)),
            graceful_shutdown: true,
        };
        let daemon = Arc::new(Daemon::new(config, runtime).unwrap());
        let (stop_tx, stop_rx) = oneshot::channel::<()>();
        let server = tokio::spawn(serve(Arc::clone(&daemon), async move {
            let _ = stop_rx.await;
        }));
        time::sleep(Duration::from_millis(50)).await;

        let client = FirecrackerClient::new(&socket);
        assert_ne!(client.ping().await.unwrap(), "");

        let started = client.start_vm(test_spec(dir.path())).await.unwrap();
        assert_eq!(started.state, MicroVmState::Running);
        assert_eq!(started.mem_size_mib, 1024);
        assert_eq!(started.uid, Some(DEFAULT_UID_BASE));

        let listed = client.list_vms().await.unwrap();
        assert_eq!(listed.len(), 1);
        let mem = client.list_vm_memory().await.unwrap();
        assert_eq!(mem[0].memory_mib, 1024);
        assert!(mem[0].active);

        let outcome = client.stop_vm("agent1-abcd1234", 5, false).await.unwrap();
        assert_eq!(outcome, StopOutcome::Graceful);

        let inspected = client.inspect_vm("agent1-abcd1234").await.unwrap().unwrap();
        assert_eq!(inspected.state, MicroVmState::Stopped);

        assert!(client.destroy_vm("agent1-abcd1234").await.unwrap());
        assert!(
            client
                .inspect_vm("agent1-abcd1234")
                .await
                .unwrap()
                .is_none()
        );

        let _ = stop_tx.send(());
        server.await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn micro_vm_015_daemon_refuses_duplicate_start_with_already_exists() {
        let dir = tempdir().unwrap();
        let config = DaemonConfig {
            socket_path: dir.path().join("firecrackerd.sock"),
            socket_group: None,
            state_dir: dir.path().join("state"),
            ..DaemonConfig::default()
        };
        let daemon = Daemon::new(
            config,
            FakeRuntime {
                alive: Arc::new(AtomicBool::new(false)),
                graceful_shutdown: true,
            },
        )
        .unwrap();
        let spec = test_spec(dir.path());
        assert!(matches!(
            daemon
                .handle_request(DaemonRequest::Start {
                    spec: Box::new(spec.clone()),
                })
                .await,
            DaemonResponse::Started { .. }
        ));
        assert!(matches!(
            daemon
                .handle_request(DaemonRequest::Start {
                    spec: Box::new(spec),
                })
                .await,
            DaemonResponse::Error {
                code: ErrorCode::AlreadyExists,
                ..
            }
        ));
    }

    #[tokio::test]
    async fn micro_vm_016_daemon_force_kills_micro_vm_after_shutdown_timeout() {
        let dir = tempdir().unwrap();
        let config = DaemonConfig {
            socket_path: dir.path().join("firecrackerd.sock"),
            socket_group: None,
            state_dir: dir.path().join("state"),
            ..DaemonConfig::default()
        };
        let daemon = Daemon::new(
            config,
            FakeRuntime {
                alive: Arc::new(AtomicBool::new(false)),
                graceful_shutdown: false,
            },
        )
        .unwrap();
        daemon
            .handle_request(DaemonRequest::Start {
                spec: Box::new(test_spec(dir.path())),
            })
            .await;

        let response = daemon
            .handle_request(DaemonRequest::Stop {
                id: "agent1-abcd1234".to_owned(),
                timeout_secs: 0,
                force: false,
            })
            .await;
        assert_eq!(
            response,
            DaemonResponse::Stopped {
                outcome: StopOutcome::ForcedAfterTimeout,
            }
        );
    }

    #[tokio::test]
    async fn micro_vm_017_daemon_reports_unexpectedly_exited_micro_vm_as_crashed_and_releases_uid()
    {
        let dir = tempdir().unwrap();
        let alive = Arc::new(AtomicBool::new(false));
        let config = DaemonConfig {
            socket_path: dir.path().join("firecrackerd.sock"),
            socket_group: None,
            state_dir: dir.path().join("state"),
            uid_span: 1,
            ..DaemonConfig::default()
        };
        let daemon = Daemon::new(
            config,
            FakeRuntime {
                alive: Arc::clone(&alive),
                graceful_shutdown: true,
            },
        )
        .unwrap();
        daemon
            .handle_request(DaemonRequest::Start {
                spec: Box::new(test_spec(dir.path())),
            })
            .await;
        alive.store(false, Ordering::SeqCst);

        let inspected = daemon
            .handle_request(DaemonRequest::Inspect {
                id: "agent1-abcd1234".to_owned(),
            })
            .await;
        assert!(matches!(
            inspected,
            DaemonResponse::Inspected {
                info: Some(MicroVmInfo {
                    state: MicroVmState::Crashed,
                    uid: None,
                    ..
                }),
            }
        ));
        // The released UID slot can immediately be allocated to a new start.
        let restarted = daemon
            .handle_request(DaemonRequest::Start {
                spec: Box::new(test_spec(dir.path())),
            })
            .await;
        assert!(matches!(
            restarted,
            DaemonResponse::Started {
                info: MicroVmInfo {
                    state: MicroVmState::Running,
                    uid: Some(DEFAULT_UID_BASE),
                    ..
                },
            }
        ));
    }

    #[tokio::test]
    async fn micro_vm_018_daemon_reloads_persisted_specs_as_stopped_on_restart() {
        let dir = tempdir().unwrap();
        let state_dir = dir.path().join("state");
        let make_config = || DaemonConfig {
            socket_path: dir.path().join("firecrackerd.sock"),
            socket_group: None,
            state_dir: state_dir.clone(),
            ..DaemonConfig::default()
        };
        let first = Daemon::new(
            make_config(),
            FakeRuntime {
                alive: Arc::new(AtomicBool::new(false)),
                graceful_shutdown: true,
            },
        )
        .unwrap();
        first
            .handle_request(DaemonRequest::Start {
                spec: Box::new(test_spec(dir.path())),
            })
            .await;
        drop(first);

        let reloaded = Daemon::new(
            make_config(),
            FakeRuntime {
                alive: Arc::new(AtomicBool::new(false)),
                graceful_shutdown: true,
            },
        )
        .unwrap();
        let inspected = reloaded
            .handle_request(DaemonRequest::Inspect {
                id: "agent1-abcd1234".to_owned(),
            })
            .await;
        assert!(matches!(
            inspected,
            DaemonResponse::Inspected {
                info: Some(MicroVmInfo {
                    state: MicroVmState::Stopped,
                    ..
                }),
            }
        ));
    }
}
