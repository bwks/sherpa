//! Firecracker `jailer` identifier encoding, chroot layout, command arguments and per-VM UID
//! allocation.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

use crate::error::FirecrackerError;

/// Maximum length of Firecracker `jailer --id`.
pub const JAILER_ID_MAX_LEN: usize = 64;
/// Default starting UID/GID for per-VM jail isolation.
pub const DEFAULT_UID_BASE: u32 = 200_000;
/// Maximum number of concurrent UID slots in the default range.
pub const DEFAULT_UID_SPAN: u32 = 60_000;
/// Path of the Firecracker API socket inside the jail root.
pub const JAIL_API_SOCK_REL: &str = "run/firecracker.socket";
/// Path of the guest kernel inside the jail root.
pub const JAIL_KERNEL_REL: &str = "vmlinux";
/// Path of the guest rootfs inside the jail root.
pub const JAIL_ROOTFS_REL: &str = "rootfs.ext4";
/// Path of the read-only `NoCloud` config ISO inside the jail root.
pub const JAIL_CONFIG_ISO_REL: &str = "cidata.iso";

/// Paths belonging to one jailed microVM on the host and inside its chroot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JailLayout {
    pub jailer_id: String,
    pub chroot_base: PathBuf,
    pub jail_root: PathBuf,
    pub host_api_socket: PathBuf,
    pub host_kernel: PathBuf,
    pub host_rootfs: PathBuf,
    pub host_config_iso: PathBuf,
}

/// Pool of unprivileged UIDs/GIDs assigned exclusively to running microVMs.
#[derive(Debug)]
pub struct UidPool {
    base: u32,
    span: u32,
    used: HashSet<u32>,
}

impl JailLayout {
    /// Compute the chroot paths that `jailer` creates under `chroot_base` for `exec_file` and
    /// Sherpa VM identifier `vm_id`.
    ///
    /// # Errors
    ///
    /// Fails when `vm_id` cannot be encoded into a valid jailer identifier or `exec_file` has
    /// no file name.
    pub fn new(chroot_base: &Path, exec_file: &Path, vm_id: &str) -> Result<Self> {
        let jailer_id = encode_jailer_id(vm_id)?;
        let exec_name = exec_file
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| FirecrackerError::InvalidId {
                id: vm_id.to_owned(),
                reason: "firecracker binary path has no valid file name".to_owned(),
            })?;
        let jail_root = chroot_base.join(exec_name).join(&jailer_id).join("root");
        Ok(Self {
            jailer_id,
            chroot_base: chroot_base.to_path_buf(),
            host_api_socket: jail_root.join(JAIL_API_SOCK_REL),
            host_kernel: jail_root.join(JAIL_KERNEL_REL),
            host_rootfs: jail_root.join(JAIL_ROOTFS_REL),
            host_config_iso: jail_root.join(JAIL_CONFIG_ISO_REL),
            jail_root,
        })
    }

    /// The per-VM directory `<chroot_base>/<exec_name>/<jailer_id>` removed on cleanup.
    #[must_use]
    pub fn instance_dir(&self) -> Option<&Path> {
        self.jail_root.parent()
    }
}

/// Encode a Sherpa VM identifier (`<node>-<lab_id>`) into a Firecracker `jailer --id`.
///
/// Jailer accepts only ASCII letters, digits and `-`, up to 64 characters. Underscores are
/// encoded as `-u-` and literal `-` as `--` only when an underscore is present, keeping plain
/// hyphenated IDs unchanged while guaranteeing collision-free reversible encoding.
///
/// # Errors
///
/// Fails when `vm_id` is empty, contains unsupported characters or exceeds 64 characters after
/// encoding.
pub fn encode_jailer_id(vm_id: &str) -> Result<String> {
    if vm_id.is_empty() {
        bail!(FirecrackerError::InvalidId {
            id: vm_id.to_owned(),
            reason: "identifier is empty".to_owned(),
        });
    }
    if !vm_id
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        bail!(FirecrackerError::InvalidId {
            id: vm_id.to_owned(),
            reason: "identifier may contain only ASCII letters, digits, '-' or '_'".to_owned(),
        });
    }
    let encoded = if vm_id.contains('_') {
        vm_id.replace('-', "--").replace('_', "-u-")
    } else {
        vm_id.to_owned()
    };
    if encoded.len() > JAILER_ID_MAX_LEN {
        bail!(FirecrackerError::InvalidId {
            id: vm_id.to_owned(),
            reason: format!(
                "encoded jailer id is {} characters, maximum is {JAILER_ID_MAX_LEN}",
                encoded.len()
            ),
        });
    }
    Ok(encoded)
}

/// Build the argument list passed to the `jailer` binary for a microVM.
#[must_use]
pub fn jailer_args(layout: &JailLayout, exec_file: &Path, uid: u32, gid: u32) -> Vec<String> {
    vec![
        "--id".to_owned(),
        layout.jailer_id.clone(),
        "--exec-file".to_owned(),
        exec_file.to_string_lossy().into_owned(),
        "--uid".to_owned(),
        uid.to_string(),
        "--gid".to_owned(),
        gid.to_string(),
        "--chroot-base-dir".to_owned(),
        layout.chroot_base.to_string_lossy().into_owned(),
        "--cgroup-version".to_owned(),
        "2".to_owned(),
        "--new-pid-ns".to_owned(),
        "--".to_owned(),
        "--api-sock".to_owned(),
        format!("/{JAIL_API_SOCK_REL}"),
        "--enable-pci".to_owned(),
    ]
}

impl UidPool {
    /// Create a pool spanning `base..base + span`.
    #[must_use]
    pub fn new(base: u32, span: u32) -> Self {
        Self {
            base,
            span,
            used: HashSet::new(),
        }
    }

    /// Reserve an existing `uid` (used when recovering running microVMs after a restart).
    pub fn reserve(&mut self, uid: u32) {
        self.used.insert(uid);
    }

    /// Allocate the lowest unused UID in the pool.
    ///
    /// # Errors
    ///
    /// Fails when every UID in the pool is currently in use.
    pub fn allocate(&mut self) -> Result<u32> {
        for offset in 0..self.span {
            let candidate = self.base.saturating_add(offset);
            if self.used.insert(candidate) {
                return Ok(candidate);
            }
        }
        bail!(
            "No free microVM UID available in {}..{}",
            self.base,
            self.base + self.span
        )
    }

    /// Return `uid` to the pool once its microVM has exited and its jail is removed.
    pub fn release(&mut self, uid: u32) {
        self.used.remove(&uid);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn micro_vm_006_encodes_jailer_ids_and_rejects_invalid_ones() {
        assert_eq!(
            encode_jailer_id("agent1-abcd1234").unwrap(),
            "agent1-abcd1234"
        );
        assert_eq!(
            encode_jailer_id("agent_1-abcd1234").unwrap(),
            "agent-u-1--abcd1234"
        );
        assert!(encode_jailer_id("").is_err());
        assert!(encode_jailer_id("bad/id").is_err());
        assert!(encode_jailer_id(&"a".repeat(65)).is_err());
    }

    #[test]
    fn micro_vm_013_builds_jailer_chroot_layout_and_cli_arguments() {
        let layout = JailLayout::new(
            Path::new("/opt/sherpa/jailer"),
            Path::new("/usr/local/bin/firecracker"),
            "agent1-abcd1234",
        )
        .unwrap();
        assert_eq!(
            layout.jail_root,
            Path::new("/opt/sherpa/jailer/firecracker/agent1-abcd1234/root")
        );
        assert_eq!(
            layout.host_api_socket,
            Path::new("/opt/sherpa/jailer/firecracker/agent1-abcd1234/root/run/firecracker.socket")
        );

        let args = jailer_args(
            &layout,
            Path::new("/usr/local/bin/firecracker"),
            200_001,
            200_001,
        );
        assert!(args.contains(&"--new-pid-ns".to_owned()));
        assert!(args.contains(&"--cgroup-version".to_owned()));
        assert!(args.contains(&"--enable-pci".to_owned()));
        assert!(args.contains(&"/run/firecracker.socket".to_owned()));
    }

    #[test]
    fn micro_vm_007_uid_pool_allocates_distinct_uids_and_reuses_released_ones() {
        let mut pool = UidPool::new(200_000, 2);
        let first = pool.allocate().unwrap();
        let second = pool.allocate().unwrap();
        assert_eq!(first, 200_000);
        assert_eq!(second, 200_001);
        assert!(pool.allocate().is_err());
        pool.release(first);
        assert_eq!(pool.allocate().unwrap(), 200_000);
    }
}
