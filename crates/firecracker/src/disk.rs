//! Provisioning, resizing and removing raw `ext4` rootfs disks for Firecracker microVMs.

use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use shared::util::is_lab_resource;
use tracing::instrument;

use crate::error::FirecrackerError;

const GIB: u64 = 1024 * 1024 * 1024;
const SPARSE_CHUNK_BYTES: usize = 64 * 1024;
const ROOTFS_DISK_MODE: u32 = 0o600;
const PARTIAL_SUFFIX: &str = ".partial";
/// File name suffix for per-node Firecracker rootfs images in the disks directory.
pub const ROOTFS_DISK_SUFFIX: &str = "-rootfs.ext4";
/// File name suffix for per-node Firecracker cloud-init seed ISOs in the disks directory.
pub const SEED_ISO_SUFFIX: &str = "-seed.iso";

struct PartialGuard {
    path: PathBuf,
    armed: bool,
}

impl Drop for PartialGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// Provision a per-node writable raw rootfs disk at `dst` from base image `src`.
///
/// Creation is exclusive: an existing file at `dst` is never overwritten. The copy is staged
/// into `<dst>.partial` using `cp --reflink=auto --sparse=always` (falling back to a
/// hole-preserving Rust copy if `cp` is unavailable), given mode `0600`, optionally grown to
/// `size_gb`, and renamed atomically into place. On any failure the partial file is removed.
///
/// # Errors
///
/// Fails when `dst` already exists, `src` cannot be read, `size_gb` is smaller than `src`, or
/// disk copy/resize fails.
#[instrument(level = "debug", fields(src = %src.display(), dst = %dst.display(), ?size_gb))]
pub fn provision_rootfs(id: &str, src: &Path, dst: &Path, size_gb: Option<u16>) -> Result<()> {
    if dst.exists() {
        bail!("MicroVM disk already exists: {}", dst.display());
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create microVM disk dir {}", parent.display()))?;
    }

    let partial = partial_path(dst);
    let _cleanup = PartialGuard {
        path: partial.clone(),
        armed: true,
    };

    copy_sparse_or_reflink(src, &partial)?;
    fs::set_permissions(&partial, Permissions::from_mode(ROOTFS_DISK_MODE))
        .with_context(|| format!("Failed to set permissions on {}", partial.display()))?;

    if let Some(gb) = size_gb {
        resize_rootfs(id, &partial, gb)?;
    }

    fs::rename(&partial, dst).with_context(|| {
        format!(
            "Failed to move provisioned rootfs {} to {}",
            partial.display(),
            dst.display()
        )
    })?;

    tracing::info!(
        id = %id,
        dst = %dst.display(),
        ?size_gb,
        "Provisioned microVM rootfs disk"
    );
    Ok(())
}

/// Grow raw rootfs image `path` to `size_gb` GiB, refusing to shrink below its current size.
///
/// Extends the file sparsely with `set_len`, then runs `e2fsck -f -p` and `resize2fs` when
/// available on the host.
///
/// # Errors
///
/// Fails when `size_gb` is smaller than the current file size or extending the file fails.
#[instrument(level = "debug", fields(path = %path.display(), size_gb))]
pub fn resize_rootfs(id: &str, path: &Path, size_gb: u16) -> Result<()> {
    let target_bytes = u64::from(size_gb) * GIB;
    let current_bytes = fs::metadata(path)
        .with_context(|| format!("Failed to read metadata of {}", path.display()))?
        .len();
    if target_bytes < current_bytes {
        bail!(FirecrackerError::ShrinkRefused {
            id: id.to_owned(),
            current_bytes,
            requested_gb: size_gb,
        });
    }
    if target_bytes == current_bytes {
        return Ok(());
    }

    let file = OpenOptions::new()
        .write(true)
        .open(path)
        .with_context(|| format!("Failed to open {} for resize", path.display()))?;
    file.set_len(target_bytes)
        .with_context(|| format!("Failed to extend {} to {size_gb} GiB", path.display()))?;
    file.sync_all()
        .with_context(|| format!("Failed to sync resized {}", path.display()))?;
    drop(file);

    try_resize_ext4(path);
    Ok(())
}

/// Remove a microVM's rootfs file at `path`. Missing files are not an error.
///
/// # Errors
///
/// Fails when `path` exists and cannot be removed.
#[instrument(level = "debug", fields(path = %path.display()))]
pub fn delete_rootfs(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("Failed to remove {}", path.display())),
    }
}

/// File path for node `node_name` in lab `lab_id` inside `disks_dir`.
#[must_use]
pub fn node_rootfs_path(disks_dir: &Path, node_name: &str, lab_id: &str) -> PathBuf {
    disks_dir.join(format!("{node_name}-{lab_id}{ROOTFS_DISK_SUFFIX}"))
}

/// Seed ISO file path for node `node_name` in lab `lab_id` inside `disks_dir`.
#[must_use]
pub fn node_seed_iso_path(disks_dir: &Path, node_name: &str, lab_id: &str) -> PathBuf {
    disks_dir.join(format!("{node_name}-{lab_id}{SEED_ISO_SUFFIX}"))
}

/// Whether `file_name` is a Firecracker disk or seed ISO belonging to lab `lab_id`.
#[must_use]
pub fn is_lab_disk(file_name: &str, lab_id: &str) -> bool {
    file_name
        .strip_suffix(ROOTFS_DISK_SUFFIX)
        .or_else(|| file_name.strip_suffix(SEED_ISO_SUFFIX))
        .is_some_and(|stem| is_lab_resource(stem, lab_id))
}

/// All Firecracker rootfs disk paths in `disks_dir` belonging to lab `lab_id`.
///
/// # Errors
///
/// Fails when `disks_dir` exists and cannot be read.
#[instrument(level = "debug", fields(disks_dir = %disks_dir.display(), %lab_id))]
pub fn list_lab_disks(disks_dir: &Path, lab_id: &str) -> Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(disks_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(error).with_context(|| format!("Failed to read {}", disks_dir.display()));
        }
    };
    let mut disks = Vec::new();
    for entry in entries {
        let entry =
            entry.with_context(|| format!("Failed to read entry in {}", disks_dir.display()))?;
        let name = entry.file_name();
        if let Some(name_str) = name.to_str()
            && is_lab_disk(name_str, lab_id)
        {
            disks.push(entry.path());
        }
    }
    disks.sort();
    Ok(disks)
}

fn partial_path(dst: &Path) -> PathBuf {
    let mut partial = dst.as_os_str().to_owned();
    partial.push(PARTIAL_SUFFIX);
    PathBuf::from(partial)
}

fn copy_sparse_or_reflink(src: &Path, dst: &Path) -> Result<()> {
    let status = Command::new("cp")
        .arg("--reflink=auto")
        .arg("--sparse=always")
        .arg("--")
        .arg(src)
        .arg(dst)
        .output();
    if let Ok(output) = status
        && output.status.success()
    {
        return Ok(());
    }
    sparse_copy_file(src, dst)
}

/// Copy `src` to `dst`, skipping all-zero chunks so the destination remains sparse.
fn sparse_copy_file(src: &Path, dst: &Path) -> Result<()> {
    let mut reader =
        File::open(src).with_context(|| format!("Failed to open base rootfs {}", src.display()))?;
    let total_len = reader
        .metadata()
        .with_context(|| format!("Failed to read metadata of {}", src.display()))?
        .len();
    let mut writer = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(ROOTFS_DISK_MODE)
        .open(dst)
        .with_context(|| format!("Failed to create staged rootfs {}", dst.display()))?;

    let mut buf = vec![0u8; SPARSE_CHUNK_BYTES];
    let mut offset = 0u64;
    loop {
        let read = reader
            .read(&mut buf)
            .with_context(|| format!("Failed to read {}", src.display()))?;
        if read == 0 {
            break;
        }
        let slice = &buf[..read];
        if slice.iter().any(|&byte| byte != 0) {
            writer
                .seek(SeekFrom::Start(offset))
                .with_context(|| format!("Failed to seek {}", dst.display()))?;
            writer
                .write_all(slice)
                .with_context(|| format!("Failed to write {}", dst.display()))?;
        }
        offset += read as u64;
    }
    writer
        .set_len(total_len)
        .with_context(|| format!("Failed to set length of {}", dst.display()))?;
    writer
        .sync_all()
        .with_context(|| format!("Failed to sync {}", dst.display()))?;
    Ok(())
}

/// Run `e2fsck -f -p` and `resize2fs` on `path` when those tools are available and the image is
/// an ext4 filesystem. Errors on non-ext4 test fixtures are logged at debug level.
fn try_resize_ext4(path: &Path) {
    let e2fsck = Command::new("e2fsck").args(["-f", "-p"]).arg(path).output();
    match e2fsck {
        Ok(output) if output.status.code().is_some_and(|code| code <= 1) => {}
        Ok(output) => {
            tracing::debug!(
                path = %path.display(),
                code = ?output.status.code(),
                "e2fsck did not succeed; skipping host resize2fs"
            );
            return;
        }
        Err(error) if error.kind() == ErrorKind::NotFound => return,
        Err(error) => {
            tracing::debug!(path = %path.display(), %error, "e2fsck failed to start");
            return;
        }
    }
    match Command::new("resize2fs").arg(path).output() {
        Ok(output) if output.status.success() => {
            tracing::debug!(path = %path.display(), "Resized ext4 filesystem on host");
        }
        Ok(output) => {
            tracing::debug!(
                path = %path.display(),
                stderr = %String::from_utf8_lossy(&output.stderr).trim(),
                "Host resize2fs did not complete; guest boot will grow filesystem"
            );
        }
        Err(error) => {
            tracing::debug!(path = %path.display(), %error, "resize2fs unavailable");
        }
    }
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    #[test]
    fn micro_vm_003_provision_copies_exclusively_with_private_mode_and_refuses_overwrite() {
        let dir = tempdir().unwrap();
        let src = dir.path().join("base.ext4");
        let dst = node_rootfs_path(dir.path(), "agent1", "abcd1234");
        let mut content = vec![0u8; 128 * 1024];
        content[0..4].copy_from_slice(b"EXT4");
        content[100_000..100_004].copy_from_slice(b"TAIL");
        fs::write(&src, &content).unwrap();

        provision_rootfs("agent1-abcd1234", &src, &dst, None).unwrap();
        assert_eq!(fs::read(&dst).unwrap(), content);
        assert_eq!(
            fs::metadata(&dst).unwrap().permissions().mode() & 0o777,
            ROOTFS_DISK_MODE
        );
        assert!(provision_rootfs("agent1-abcd1234", &src, &dst, None).is_err());
    }

    #[test]
    fn micro_vm_004_resize_grows_sparsely_and_refuses_shrinking() {
        let dir = tempdir().unwrap();
        let disk = dir.path().join("agent1-abcd1234-rootfs.ext4");
        fs::write(&disk, b"data").unwrap();

        resize_rootfs("agent1-abcd1234", &disk, 1).unwrap();
        assert_eq!(fs::metadata(&disk).unwrap().len(), GIB);

        let err = resize_rootfs("agent1-abcd1234", &disk, 0).unwrap_err();
        assert!(matches!(
            err.downcast_ref::<FirecrackerError>(),
            Some(FirecrackerError::ShrinkRefused { .. })
        ));
    }

    #[test]
    fn micro_vm_005_lab_disk_matching_only_selects_exact_lab_id() {
        let dir = tempdir().unwrap();
        let mine = node_rootfs_path(dir.path(), "agent1", "lab1");
        let other = node_rootfs_path(dir.path(), "agent1", "lab10");
        fs::write(&mine, b"a").unwrap();
        fs::write(&other, b"b").unwrap();

        assert!(is_lab_disk("agent1-lab1-rootfs.ext4", "lab1"));
        assert!(!is_lab_disk("agent1-lab10-rootfs.ext4", "lab1"));
        assert_eq!(list_lab_disks(dir.path(), "lab1").unwrap(), vec![mine]);
    }
}
