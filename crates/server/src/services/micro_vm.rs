//! Firecracker microVM provisioning, kernel resolution, spec persistence, and lifecycle helpers.

use std::fs::{self, Permissions};
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use firecracker::{
    FirecrackerClient, FirecrackerError, MicroVmInterface, MicroVmSpec, MicroVmState, StopOutcome,
    delete_rootfs, list_lab_disks, node_rootfs_path, node_seed_iso_path, provision_rootfs,
};
use shared::data::{
    Config, DestroyError, DestroySummary, NodeConfig, NodeInterface, NodeKind, NodeModel,
    NodeSetupData, PeerSide, StatusKind,
};
use shared::konst::{
    KVM_OUI, MICRO_VM_DEFAULT_BOOT_ARGS, MICRO_VM_DISK_FILENAME, MICRO_VM_KERNEL_FILENAME,
    MTU_JUMBO_NET,
};
use shared::util::{self, is_lab_resource};
use tokio::task;
use tracing::instrument;

use crate::konst::{
    CONSOLE_GROUP, MICRO_VM_BRIDGE_TAP_PREFIX, MICRO_VM_DIR, MICRO_VM_MGMT_TAP_PREFIX,
    NODE_CONFIG_DIR_MODE, NODE_CONFIG_FILE_MODE, TAP_PREFIX,
};
use crate::services::console::{self, ConsoleKind};
use crate::services::error::{ServiceError, Unexpected};
use crate::services::image_lifecycle::ImageLease;
use crate::services::image_store::{ImageKind, ImagePaths};
use crate::services::node_resources;
use crate::services::progress::ProgressSender;

/// Seconds to wait for a graceful `SendCtrlAltDel` shutdown before forcing termination.
const MICRO_VM_SHUTDOWN_TIMEOUT_SECS: u64 = 15;
const MANAGEMENT_BRIDGE_PREFIX: &str = "brm";

/// Resolved Firecracker kernel image record and filesystem path.
#[derive(Debug, Clone)]
pub(crate) struct ResolvedKernel {
    pub(crate) image: NodeConfig,
    pub(crate) path: PathBuf,
}

/// Everything required to provision and start one Firecracker microVM node.
#[derive(Debug, Clone)]
pub(crate) struct MicroVmProvision {
    pub(crate) lab_dir: String,
    pub(crate) node_name: String,
    pub(crate) base_rootfs: PathBuf,
    pub(crate) size_gb: Option<u16>,
    pub(crate) staged_seed_iso: Option<PathBuf>,
    pub(crate) spec: MicroVmSpec,
}

/// Inputs required to build a [`MicroVmProvision`] for one node.
pub(crate) struct ProvisionInput<'a> {
    pub(crate) lab_id: &'a str,
    pub(crate) lab_dir: &'a str,
    pub(crate) config: &'a Config,
    pub(crate) node: &'a topology::NodeExpanded,
    pub(crate) node_data: &'a NodeSetupData,
    pub(crate) node_image: &'a NodeConfig,
    pub(crate) node_images: &'a [NodeConfig],
    pub(crate) mgmt_mac: &'a str,
    pub(crate) staged_seed_iso: Option<PathBuf>,
}

/// Resolve the `firecracker_kernel` image version and `vmlinux` path for a microVM node.
///
/// Priority: manifest `node.micro_vm.kernel` -> image `micro_vm.kernel` -> default
/// `firecracker_kernel` (`micro_vm`) image in `node_images`.
///
/// # Errors
///
/// Fails with [`ServiceError::Invalid`] when no matching `firecracker_kernel` image is recorded
/// or its `vmlinux` file is missing on disk.
pub(crate) fn resolve_kernel(
    node: &topology::NodeExpanded,
    node_image: &NodeConfig,
    node_images: &[NodeConfig],
    images_dir: &str,
) -> Result<ResolvedKernel> {
    let requested_version = node
        .micro_vm
        .as_ref()
        .and_then(|mv| mv.kernel.as_deref())
        .or_else(|| node_image.micro_vm().and_then(|mv| mv.kernel.as_deref()));

    let kernel_image = match requested_version {
        Some(version) => node_images
            .iter()
            .find(|img| {
                img.model == NodeModel::FirecrackerKernel
                    && img.kind() == NodeKind::MicroVm
                    && img.version == version
            })
            .cloned()
            .ok_or_else(|| {
                ServiceError::Invalid(format!(
                    "MicroVM node '{}' requests kernel version '{version}', which is not imported. \
                     Import it with: sherpa server image import --model firecracker_kernel \
                     --kind micro_vm --version {version} --src <vmlinux>",
                    node.name
                ))
            })?,
        None => node_images
            .iter()
            .find(|img| {
                img.model == NodeModel::FirecrackerKernel
                    && img.kind() == NodeKind::MicroVm
                    && img.default
            })
            .cloned()
            .ok_or_else(|| {
                ServiceError::Invalid(format!(
                    "MicroVM node '{}' needs a default 'firecracker_kernel' image, but none is imported. \
                     Import one with: sherpa server image import --model firecracker_kernel \
                     --kind micro_vm --version <version> --src <vmlinux> --default",
                    node.name
                ))
            })?,
    };

    let path = ImagePaths::at(images_dir)
        .version_dir(
            NodeModel::FirecrackerKernel,
            ImageKind::MicroVm,
            &kernel_image.version,
        )
        .join(MICRO_VM_KERNEL_FILENAME);
    if !path.is_file() {
        bail!(ServiceError::Invalid(format!(
            "Firecracker kernel file missing for node '{}' (version '{}'): {}",
            node.name,
            kernel_image.version,
            path.display()
        )));
    }
    Ok(ResolvedKernel {
        image: kernel_image,
        path,
    })
}

/// Resolve kernel boot arguments for a microVM node.
///
/// Priority: manifest `node.micro_vm.boot_args` -> image `micro_vm.boot_args` ->
/// [`MICRO_VM_DEFAULT_BOOT_ARGS`].
#[must_use]
pub(crate) fn resolve_boot_args(node: &topology::NodeExpanded, node_image: &NodeConfig) -> String {
    node.micro_vm
        .as_ref()
        .and_then(|mv| mv.boot_args.as_deref())
        .or_else(|| node_image.micro_vm().and_then(|mv| mv.boot_args.as_deref()))
        .unwrap_or(MICRO_VM_DEFAULT_BOOT_ARGS)
        .to_owned()
}

/// Build the `MicroVmSpec` and provisioning inputs for a microVM node.
///
/// # Errors
///
/// Fails when the kernel image is missing, console socket path exceeds the UNIX socket limit,
/// or the node image is not a `MicroVm` image.
pub(crate) fn build_provision(input: ProvisionInput<'_>) -> Result<MicroVmProvision> {
    let ProvisionInput {
        lab_id,
        lab_dir,
        config,
        node,
        node_data,
        node_image,
        node_images,
        mgmt_mac,
        staged_seed_iso,
    } = input;
    let kernel = resolve_kernel(node, node_image, node_images, &config.images_dir)?;
    let boot_args = resolve_boot_args(node, node_image);
    let resources = node_resources::planned_resources(node, node_image);
    let vcpu_count = resources.cpu_count.unwrap_or(node_image.cpu.count);
    let mem_size_mib = resources.memory.unwrap_or(node_image.memory);
    let image_mtu = node_image
        .interface_mtu()
        .with_context(|| format!("MicroVM image {} has no interface MTU", node_image.model))?;

    let disks_dir = Path::new(&config.firecracker.disks_dir);
    let rootfs_path = node_rootfs_path(disks_dir, &node.name, lab_id);
    let config_iso_path = staged_seed_iso
        .as_ref()
        .map(|_| node_seed_iso_path(disks_dir, &node.name, lab_id));

    let base_rootfs = ImagePaths::at(&config.images_dir)
        .version_dir(node_image.model, ImageKind::MicroVm, &node_image.version)
        .join(MICRO_VM_DISK_FILENAME);

    let console_socket = PathBuf::from(console::lab_socket(
        lab_id,
        &format!("{}.{}", node_data.index, ConsoleKind::Serial.suffix()),
    )?);

    let interfaces = build_interfaces(lab_id, node_data, mgmt_mac, image_mtu);

    let spec = MicroVmSpec {
        id: format!("{}-{lab_id}", node.name),
        lab_id: lab_id.to_owned(),
        node_name: node.name.clone(),
        vcpu_count,
        mem_size_mib,
        kernel_path: kernel.path,
        boot_args,
        rootfs_path,
        config_iso_path,
        console_socket,
        console_group: Some(CONSOLE_GROUP.to_owned()),
        interfaces,
    };

    Ok(MicroVmProvision {
        lab_dir: lab_dir.to_owned(),
        node_name: node.name.clone(),
        base_rootfs,
        size_gb: node.boot_disk.size,
        staged_seed_iso,
        spec,
    })
}

fn build_interfaces(
    lab_id: &str,
    node_data: &NodeSetupData,
    mgmt_mac: &str,
    image_mtu: u16,
) -> Vec<MicroVmInterface> {
    let mgmt_bridge = format!("{MANAGEMENT_BRIDGE_PREFIX}-{lab_id}");
    let mut interfaces = Vec::new();
    for iface in &node_data.interfaces {
        match &iface.data {
            NodeInterface::Management => {
                interfaces.push(MicroVmInterface {
                    iface_id: iface.name.clone(),
                    host_tap: format!("{MICRO_VM_MGMT_TAP_PREFIX}{}-{lab_id}", node_data.index),
                    host_alias: format!("{lab_id}-microvm-mgmt-{}::{}", node_data.name, iface.name),
                    guest_mac: mgmt_mac.to_owned(),
                    mtu: image_mtu,
                    bridge: Some(mgmt_bridge.clone()),
                });
            }
            NodeInterface::Peer(peer) => {
                let side = match peer.this_side {
                    PeerSide::A => "a",
                    PeerSide::B => "b",
                };
                interfaces.push(MicroVmInterface {
                    iface_id: iface.name.clone(),
                    host_tap: format!("{TAP_PREFIX}{side}{}-{lab_id}", peer.link_index),
                    host_alias: format!("{lab_id}-p2p-microvm-{}::{}", node_data.name, iface.name),
                    guest_mac: util::random_mac(KVM_OUI),
                    mtu: MTU_JUMBO_NET,
                    bridge: None,
                });
            }
            NodeInterface::Bridge(bridge) => {
                interfaces.push(MicroVmInterface {
                    iface_id: iface.name.clone(),
                    host_tap: format!(
                        "{MICRO_VM_BRIDGE_TAP_PREFIX}{}i{}-{lab_id}",
                        node_data.index, iface.index
                    ),
                    host_alias: format!(
                        "{lab_id}-bridge-microvm-{}::{}",
                        node_data.name, iface.name
                    ),
                    guest_mac: util::random_mac(KVM_OUI),
                    mtu: image_mtu,
                    bridge: Some(bridge.name.clone()),
                });
            }
            NodeInterface::Disabled | NodeInterface::Reserved => {}
        }
    }
    interfaces
}

/// Path to the persisted JSON spec for `node_name` inside `lab_dir`.
#[must_use]
pub(crate) fn spec_path(lab_dir: &Path, node_name: &str) -> PathBuf {
    lab_dir.join(MICRO_VM_DIR).join(format!("{node_name}.json"))
}

/// Persist `spec` to `<lab_dir>/microvm.d/<node_name>.json` with mode `0600` so `resume` can
/// cold-boot the microVM later.
///
/// # Errors
///
/// Fails when the directory cannot be created or the spec file cannot be written.
#[instrument(level = "debug", skip(spec), fields(lab_dir = %lab_dir.display(), %node_name))]
pub(crate) fn save_spec(lab_dir: &Path, node_name: &str, spec: &MicroVmSpec) -> Result<()> {
    let dir = lab_dir.join(MICRO_VM_DIR);
    util::create_dir_with_permissions(&dir, NODE_CONFIG_DIR_MODE)?;
    let json = serde_json::to_vec_pretty(spec)
        .with_context(|| format!("Failed to serialize microVM spec for '{node_name}'"))?;
    util::write_file_with_permissions(&spec_path(lab_dir, node_name), &json, NODE_CONFIG_FILE_MODE)
}

/// Load a previously persisted `MicroVmSpec` for `node_name` in `lab_dir`.
///
/// # Errors
///
/// Fails when the spec file cannot be read or parsed.
#[instrument(level = "debug", fields(lab_dir = %lab_dir.display(), %node_name))]
pub(crate) fn load_spec(lab_dir: &Path, node_name: &str) -> Result<MicroVmSpec> {
    let path = spec_path(lab_dir, node_name);
    let data = fs::read(&path)
        .with_context(|| format!("Failed to read microVM spec {}", path.display()))?;
    serde_json::from_slice(&data)
        .with_context(|| format!("Failed to parse microVM spec {}", path.display()))
}

/// Remove a persisted `MicroVmSpec` for `node_name`. Missing files are not an error.
///
/// # Errors
///
/// Fails when the file exists and cannot be deleted.
#[instrument(level = "debug", fields(lab_dir = %lab_dir.display(), %node_name))]
pub(crate) fn remove_spec(lab_dir: &Path, node_name: &str) -> Result<()> {
    let path = spec_path(lab_dir, node_name);
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => {
            Err(error).with_context(|| format!("Failed to remove microVM spec {}", path.display()))
        }
    }
}

/// Provision rootfs + optional seed ISO and persist `spec` for a microVM.
///
/// Holds `image_leases` across the blocking disk copy so an image delete cannot race provisioning.
///
/// # Errors
///
/// Fails when disk provisioning or spec persistence fails.
#[instrument(skip(provision, image_leases, progress), fields(vm_id = %provision.spec.id))]
pub(crate) async fn provision_disks(
    provision: MicroVmProvision,
    image_leases: Vec<ImageLease>,
    progress: &ProgressSender,
) -> Result<MicroVmProvision> {
    let node_name = provision.node_name.clone();
    let vm_id = provision.spec.id.clone();
    let _ = progress.send_status(
        format!("Provisioning microVM disk for {node_name}..."),
        StatusKind::Progress,
    );

    let base_rootfs = provision.base_rootfs.clone();
    let target_rootfs = provision.spec.rootfs_path.clone();
    let size_gb = provision.size_gb;
    let staged_seed = provision.staged_seed_iso.clone();
    let target_seed = provision.spec.config_iso_path.clone();
    let id_for_disk = vm_id.clone();

    task::spawn_blocking(move || -> Result<()> {
        let _leases = image_leases;
        provision_rootfs(&id_for_disk, &base_rootfs, &target_rootfs, size_gb)?;
        if let (Some(src), Some(dst)) = (staged_seed, target_seed) {
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent).with_context(|| {
                    format!("Failed to create microVM disk dir {}", parent.display())
                })?;
            }
            fs::copy(&src, &dst).with_context(|| {
                format!(
                    "Failed to copy microVM seed ISO {} to {}",
                    src.display(),
                    dst.display()
                )
            })?;
            fs::set_permissions(&dst, Permissions::from_mode(NODE_CONFIG_FILE_MODE))
                .with_context(|| format!("Failed to set permissions on {}", dst.display()))?;
        }
        Ok(())
    })
    .await
    .context("MicroVM disk provisioning task panicked")??;

    save_spec(Path::new(&provision.lab_dir), &node_name, &provision.spec)?;
    Ok(provision)
}

/// Start an already-provisioned microVM via `sherpa-firecrackerd`.
///
/// # Errors
///
/// Fails when `sherpa-firecrackerd` fails to start the microVM.
#[instrument(skip(client, provision, progress), fields(vm_id = %provision.spec.id))]
pub(crate) async fn start_provisioned(
    client: &FirecrackerClient,
    provision: MicroVmProvision,
    progress: &ProgressSender,
) -> Result<()> {
    let node_name = provision.node_name;
    let vm_id = provision.spec.id.clone();
    let _ = progress.send_status(
        format!("Starting microVM: {node_name}"),
        StatusKind::Progress,
    );
    client
        .start_vm(provision.spec)
        .await
        .with_context(|| format!("Failed to start microVM '{vm_id}'"))?;
    let _ = progress.send_status(format!("MicroVM {node_name} started"), StatusKind::Done);
    Ok(())
}

/// Stop a running microVM cleanly via `sherpa-firecrackerd`.
///
/// # Errors
///
/// Fails when `sherpa-firecrackerd` cannot be reached or fails to stop the microVM.
#[instrument(skip(client), fields(%vm_id))]
pub(crate) async fn stop_micro_vm(client: &FirecrackerClient, vm_id: &str) -> Result<StopOutcome> {
    match client
        .stop_vm(vm_id, MICRO_VM_SHUTDOWN_TIMEOUT_SECS, false)
        .await
    {
        Ok(outcome) => Ok(outcome),
        Err(error)
            if matches!(
                error.downcast_ref::<FirecrackerError>(),
                Some(FirecrackerError::NotFound { .. })
            ) =>
        {
            Ok(StopOutcome::AlreadyStopped)
        }
        Err(error) => Err(error).with_context(|| format!("Failed to stop microVM '{vm_id}'")),
    }
}

/// Destroy one microVM, its rootfs disk, its seed ISO, and its persisted spec.
///
/// # Errors
///
/// Fails when `sherpa-firecrackerd` fails to destroy the VM (other than `NotFound`) or disk deletion
/// fails.
#[instrument(skip(client), fields(%lab_id, %node_name))]
pub(crate) async fn destroy_single(
    client: &FirecrackerClient,
    disks_dir: &Path,
    lab_dir: &Path,
    node_name: &str,
    lab_id: &str,
) -> Result<()> {
    let vm_id = format!("{node_name}-{lab_id}");
    match client.destroy_vm(&vm_id).await {
        Ok(_) => {}
        Err(error)
            if matches!(
                error.downcast_ref::<FirecrackerError>(),
                Some(FirecrackerError::NotFound { .. })
            ) => {}
        Err(error) => {
            return Err(error).with_context(|| format!("Failed to destroy microVM '{vm_id}'"));
        }
    }
    delete_rootfs(&node_rootfs_path(disks_dir, node_name, lab_id))?;
    delete_rootfs(&node_seed_iso_path(disks_dir, node_name, lab_id))?;
    remove_spec(lab_dir, node_name)?;
    Ok(())
}

/// Destroy all Firecracker microVMs and disks belonging to `lab_id`.
///
/// If `sherpa-firecrackerd` is unreachable and no lab disks exist in `disks_dir`, this is a no-op so
/// labs without microVMs destroy cleanly on hosts that do not run `sherpa-firecrackerd`.
#[instrument(skip(client, summary, errors), fields(%lab_id), level = "debug")]
pub(crate) async fn destroy_lab_micro_vms(
    client: &FirecrackerClient,
    disks_dir: &Path,
    lab_id: &str,
    summary: &mut DestroySummary,
    errors: &mut Vec<DestroyError>,
) {
    let lab_disks = match list_lab_disks(disks_dir, lab_id) {
        Ok(disks) => disks,
        Err(error) => {
            errors.push(DestroyError::new(
                "disk",
                disks_dir.to_string_lossy(),
                Unexpected::log(&error, "Failed to list microVM disks").to_string(),
            ));
            Vec::new()
        }
    };

    let mut had_vm_error = false;
    match client.list_vms().await {
        Ok(vms) => {
            for vm in vms.into_iter().filter(|vm| is_lab_resource(&vm.id, lab_id)) {
                match client.destroy_vm(&vm.id).await {
                    Ok(_) => {
                        summary.vms_destroyed.push(vm.id.clone());
                        tracing::info!(vm_id = %vm.id, "Destroyed microVM");
                    }
                    Err(error)
                        if matches!(
                            error.downcast_ref::<FirecrackerError>(),
                            Some(FirecrackerError::NotFound { .. })
                        ) =>
                    {
                        summary.vms_destroyed.push(vm.id.clone());
                        tracing::info!(vm_id = %vm.id, "MicroVM already removed");
                    }
                    Err(error) => {
                        had_vm_error = true;
                        summary.vms_failed.push(vm.id.clone());
                        errors.push(DestroyError::new(
                            "micro_vm",
                            &vm.id,
                            Unexpected::log(&error, "Failed to destroy a microVM").to_string(),
                        ));
                    }
                }
            }
        }
        Err(error)
            if lab_disks.is_empty()
                && matches!(
                    error.downcast_ref::<FirecrackerError>(),
                    Some(FirecrackerError::DaemonUnavailable { .. })
                ) =>
        {
            tracing::debug!(
                %lab_id,
                "sherpa-firecrackerd unavailable and no microVM disks present; skipping microVM cleanup"
            );
            return;
        }
        Err(error) => {
            had_vm_error = true;
            errors.push(DestroyError::new(
                "micro_vm",
                "sherpa-firecrackerd",
                Unexpected::log(&error, "Failed to connect to sherpa-firecrackerd").to_string(),
            ));
        }
    }

    if had_vm_error {
        return;
    }

    for disk in &lab_disks {
        let label = disk.file_name().map_or_else(
            || disk.to_string_lossy().into_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        match delete_rootfs(disk) {
            Ok(()) => {
                summary.disks_deleted.push(label);
                tracing::info!(disk = %disk.display(), "Deleted microVM disk");
            }
            Err(error) => {
                summary.disks_failed.push(label.clone());
                errors.push(DestroyError::new(
                    "disk",
                    label,
                    Unexpected::log(&error, "Failed to delete a microVM disk").to_string(),
                ));
            }
        }
    }
}

/// Inspect whether `vm_id` is currently tracked in `sherpa-firecrackerd`, returning `None` if not found.
///
/// # Errors
///
/// Fails when `sherpa-firecrackerd` cannot be reached or returns an error.
#[instrument(skip(client), fields(%vm_id), level = "debug")]
pub(crate) async fn inspect_state(
    client: &FirecrackerClient,
    vm_id: &str,
) -> Result<Option<MicroVmState>> {
    match client.inspect_vm(vm_id).await {
        Ok(Some(info)) => Ok(Some(info.state)),
        Ok(None) => Ok(None),
        Err(error) => Err(error).with_context(|| format!("Failed to inspect microVM '{vm_id}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::data::{
        BridgeInterface, InterfaceData, InterfaceState, KindSettings, ModelKind, PeerInterface,
    };
    use tempfile::tempdir;
    use topology::{NodeExpanded, NodeMicroVm};

    fn kernel_image(version: &str, default: bool) -> NodeConfig {
        NodeConfig {
            version: version.to_owned(),
            default,
            ..ModelKind::new(NodeModel::FirecrackerKernel, Some(NodeKind::MicroVm))
                .unwrap()
                .node_config()
        }
    }

    fn ubuntu_micro_vm_image(kernel: Option<&str>, boot_args: Option<&str>) -> NodeConfig {
        let mut img = ModelKind::new(NodeModel::UbuntuLinux, Some(NodeKind::MicroVm))
            .unwrap()
            .node_config();
        "26.04".clone_into(&mut img.version);
        if let KindSettings::MicroVm(mv) = &mut img.settings {
            mv.kernel = kernel.map(str::to_owned);
            mv.boot_args = boot_args.map(str::to_owned);
        }
        img
    }

    fn write_kernel_file(root: &Path, version: &str) -> PathBuf {
        let path = ImagePaths::at(root)
            .version_dir(NodeModel::FirecrackerKernel, ImageKind::MicroVm, version)
            .join(MICRO_VM_KERNEL_FILENAME);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"ELF").unwrap();
        path
    }

    #[test]
    fn micro_vm_010_kernel_resolution_prefers_manifest_then_image_then_default() {
        let dir = tempdir().unwrap();
        let p_default = write_kernel_file(dir.path(), "6.18.0");
        let p_image = write_kernel_file(dir.path(), "6.18.1");
        let p_manifest = write_kernel_file(dir.path(), "6.18.2");
        let images = vec![
            kernel_image("6.18.0", true),
            kernel_image("6.18.1", false),
            kernel_image("6.18.2", false),
        ];
        let images_dir = dir.path().to_str().unwrap();

        let node_plain = topology::NodeExpanded {
            name: "agent1".to_owned(),
            model_kind: ModelKind::new(NodeModel::UbuntuLinux, Some(NodeKind::MicroVm)).unwrap(),
            ..Default::default()
        };
        let img_no_kernel = ubuntu_micro_vm_image(None, None);
        assert_eq!(
            resolve_kernel(&node_plain, &img_no_kernel, &images, images_dir)
                .unwrap()
                .path,
            p_default
        );

        let img_with_kernel = ubuntu_micro_vm_image(Some("6.18.1"), None);
        assert_eq!(
            resolve_kernel(&node_plain, &img_with_kernel, &images, images_dir)
                .unwrap()
                .path,
            p_image
        );

        let node_override = topology::NodeExpanded {
            micro_vm: Some(NodeMicroVm {
                kernel: Some("6.18.2".to_owned()),
                boot_args: Some("console=ttyS0 quiet".to_owned()),
            }),
            ..node_plain
        };
        assert_eq!(
            resolve_kernel(&node_override, &img_with_kernel, &images, images_dir)
                .unwrap()
                .path,
            p_manifest
        );
        assert_eq!(
            resolve_boot_args(&node_override, &img_with_kernel),
            "console=ttyS0 quiet"
        );
        assert_eq!(
            resolve_boot_args(&NodeExpanded::default(), &img_no_kernel),
            MICRO_VM_DEFAULT_BOOT_ARGS
        );
    }

    #[test]
    fn micro_vm_011_missing_kernel_image_or_file_is_refused() {
        let dir = tempdir().unwrap();
        let images_dir = dir.path().to_str().unwrap();
        let node = topology::NodeExpanded {
            name: "agent1".to_owned(),
            model_kind: ModelKind::new(NodeModel::UbuntuLinux, Some(NodeKind::MicroVm)).unwrap(),
            ..Default::default()
        };
        let img = ubuntu_micro_vm_image(None, None);

        assert!(resolve_kernel(&node, &img, &[], images_dir).is_err());

        // DB record exists, but vmlinux file is absent on disk.
        let images = vec![kernel_image("6.18.0", true)];
        assert!(resolve_kernel(&node, &img, &images, images_dir).is_err());
    }

    #[test]
    fn micro_vm_012_spec_build_assigns_management_p2p_and_bridge_taps() {
        let dir = tempdir().unwrap();
        let lab_dir = dir.path().join("lab1");
        fs::create_dir_all(&lab_dir).unwrap();
        let _kernel_path = write_kernel_file(dir.path(), "6.18.0");
        let images = vec![kernel_image("6.18.0", true)];

        let mut cfg = util::default_config();
        cfg.images_dir = dir.path().to_string_lossy().into_owned();
        cfg.firecracker.disks_dir = dir.path().join("disks").to_string_lossy().into_owned();

        let node = topology::NodeExpanded {
            name: "agent1".to_owned(),
            index: 2,
            model_kind: ModelKind::new(NodeModel::UbuntuLinux, Some(NodeKind::MicroVm)).unwrap(),
            memory: Some(1024),
            ..Default::default()
        };
        let img = ubuntu_micro_vm_image(None, None);
        let setup = NodeSetupData {
            name: "agent1".to_owned(),
            index: 2,
            management_network: "sherpa-management-abcd1234".to_owned(),
            isolated_network: None,
            reserved_network: None,
            interfaces: vec![
                InterfaceData {
                    name: "eth0".to_owned(),
                    index: 0,
                    state: InterfaceState::Enabled,
                    data: NodeInterface::Management,
                },
                InterfaceData {
                    name: "eth1".to_owned(),
                    index: 1,
                    state: InterfaceState::Enabled,
                    data: NodeInterface::Peer(PeerInterface {
                        link_index: 0,
                        this_node: "agent1".to_owned(),
                        this_node_index: 2,
                        this_interface: "eth1".to_owned(),
                        this_interface_index: 1,
                        this_side: PeerSide::A,
                        peer_node: "r1".to_owned(),
                        peer_node_index: 1,
                        peer_interface: "eth1".to_owned(),
                        peer_interface_index: 1,
                        peer_side: PeerSide::B,
                    }),
                },
                InterfaceData {
                    name: "eth2".to_owned(),
                    index: 2,
                    state: InterfaceState::Enabled,
                    data: NodeInterface::Bridge(BridgeInterface {
                        name: "brs0-abcd1234".to_owned(),
                    }),
                },
                InterfaceData {
                    name: "eth3".to_owned(),
                    index: 3,
                    state: InterfaceState::Disabled,
                    data: NodeInterface::Disabled,
                },
            ],
        };

        let provision = build_provision(ProvisionInput {
            lab_id: "abcd1234",
            lab_dir: lab_dir.to_str().unwrap(),
            config: &cfg,
            node: &node,
            node_data: &setup,
            node_image: &img,
            node_images: &images,
            mgmt_mac: "52:54:00:aa:bb:cc",
            staged_seed_iso: Some(dir.path().join("staged.iso")),
        })
        .unwrap();

        assert_eq!(provision.spec.id, "agent1-abcd1234");
        assert_eq!(provision.spec.mem_size_mib, 1024);
        assert_eq!(provision.spec.interfaces.len(), 3);
        assert_eq!(provision.spec.interfaces[0].host_tap, "mvm2-abcd1234");
        assert_eq!(
            provision.spec.interfaces[0].bridge.as_deref(),
            Some("brm-abcd1234")
        );
        assert_eq!(provision.spec.interfaces[1].host_tap, "tpa0-abcd1234");
        assert_eq!(provision.spec.interfaces[1].bridge, None);
        assert_eq!(provision.spec.interfaces[2].host_tap, "mvb2i2-abcd1234");
        assert_eq!(
            provision.spec.interfaces[2].bridge.as_deref(),
            Some("brs0-abcd1234")
        );
    }

    #[test]
    fn micro_vm_019_persisted_spec_saves_reloads_and_removes_cleanly() {
        let dir = tempdir().unwrap();
        let lab_dir = dir.path().join("lab");
        let spec = MicroVmSpec {
            id: "agent1-abcd1234".to_owned(),
            lab_id: "abcd1234".to_owned(),
            node_name: "agent1".to_owned(),
            vcpu_count: 2,
            mem_size_mib: 1024,
            kernel_path: dir.path().join("vmlinux"),
            boot_args: MICRO_VM_DEFAULT_BOOT_ARGS.to_owned(),
            rootfs_path: dir.path().join("agent1-abcd1234-rootfs.ext4"),
            config_iso_path: None,
            console_socket: dir.path().join("1.serial"),
            console_group: Some(CONSOLE_GROUP.to_owned()),
            interfaces: Vec::new(),
        };

        save_spec(&lab_dir, "agent1", &spec).unwrap();
        assert_eq!(load_spec(&lab_dir, "agent1").unwrap(), spec);
        remove_spec(&lab_dir, "agent1").unwrap();
        assert!(load_spec(&lab_dir, "agent1").is_err());
        // Removing an already-missing spec succeeds.
        remove_spec(&lab_dir, "agent1").unwrap();
    }

    #[tokio::test]
    async fn micro_vm_021_destroy_skips_when_daemon_unreachable_without_disks_and_reports_error_with_disks()
     {
        let dir = tempdir().unwrap();
        let client = FirecrackerClient::new(dir.path().join("missing.sock"));

        let mut summary = DestroySummary::default();
        let mut errors = Vec::new();
        destroy_lab_micro_vms(&client, dir.path(), "abcd1234", &mut summary, &mut errors).await;
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(summary.vms_destroyed, Vec::<String>::new());

        let disk = node_rootfs_path(dir.path(), "agent1", "abcd1234");
        fs::write(&disk, b"rootfs").unwrap();
        destroy_lab_micro_vms(&client, dir.path(), "abcd1234", &mut summary, &mut errors).await;
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].resource_type, "micro_vm");
        assert!(disk.exists(), "disk kept when daemon could not be reached");
    }
}
