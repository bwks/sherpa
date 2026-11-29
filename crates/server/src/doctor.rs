use std::ffi::{CString, OsStr};
use std::os::fd::AsFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use nix::NixPath;
use nix::dir::Dir;
use nix::errno::Errno;
use nix::fcntl::{AT_FDCWD, OFlag};
use nix::sys::stat::{FchmodatFlags, Mode, fchmod, fchmodat};
use tracing::instrument;

use shared::konst::SHERPA_IMAGES_PATH;
use shared::util::term_msg_surround;

use crate::konst::{IMAGE_FILE_MODE, IMAGE_FOLDER_MODE, SHERPA_BLANK_DISK_DIR};

/// Every folder under the images folder.
const FOLDER_MODE: Mode = Mode::from_bits_truncate(IMAGE_FOLDER_MODE);
/// Any other file under the images folder.
const FILE_MODE: Mode = Mode::from_bits_truncate(IMAGE_FILE_MODE);
/// A blank disk template: only sherpad, as `sherpa`, its owner, reads it, to copy it.
const BLANK_DISK_FILE_MODE: Mode = Mode::from_bits_truncate(0o400);
/// How a folder under the images folder is opened: to read, and never through a symlink.
const FOLDER_OPEN_FLAGS: OFlag = OFlag::O_RDONLY
    .union(OFlag::O_DIRECTORY)
    .union(OFlag::O_NOFOLLOW)
    .union(OFlag::O_CLOEXEC);

/// Fix the server's local state: with `images`, the permissions of the node images.
///
/// # Errors
///
/// Fails when the image permissions cannot be changed.
pub fn doctor(images: bool) -> Result<()> {
    if images {
        term_msg_surround("Fixing node image permissions");
        let images = Path::new(SHERPA_IMAGES_PATH);
        for link in set_image_modes(images, images)? {
            println!("Skipped symlink {}", link.display());
        }
    }
    Ok(())
}

/// Set `path`, the images folder `images` or a folder or file under it, and everything under it
/// to the image modes without following a symlink, returning the symlinks it skipped.
///
/// # Errors
///
/// Fails when a folder cannot be opened or read, or a mode cannot be set.
#[instrument(level = "debug", fields(images = %images.display(), path = %path.display()))]
pub(crate) fn set_image_modes(images: &Path, path: &Path) -> Result<Vec<PathBuf>> {
    let mut links = Vec::new();
    let blank_disks = images.join(SHERPA_BLANK_DISK_DIR);
    let file_mode = if path.parent() == Some(blank_disks.as_path()) {
        BLANK_DISK_FILE_MODE
    } else {
        FILE_MODE
    };
    fix_entry(
        AT_FDCWD,
        path.as_os_str(),
        path,
        &blank_disks,
        file_mode,
        &mut links,
    )?;
    Ok(links)
}

/// Set the open `folder` at `path` to `FOLDER_MODE` and its entries to the image modes, the
/// files of the blank disk folder `blank_disks` to the blank disk mode, adding each symlink found
/// to `links`.
fn fix_folder(
    mut folder: Dir,
    path: &Path,
    blank_disks: &Path,
    file_mode: Mode,
    links: &mut Vec<PathBuf>,
) -> Result<()> {
    fchmod(&folder, FOLDER_MODE)
        .with_context(|| format!("Failed to set the mode of {}", path.display()))?;
    let file_mode = if path == blank_disks {
        BLANK_DISK_FILE_MODE
    } else {
        file_mode
    };
    let names = folder
        .iter()
        .map(|entry| entry.map(|entry| entry.file_name().to_owned()))
        .collect::<Result<Vec<CString>, Errno>>()
        .with_context(|| format!("Failed to read {}", path.display()))?;
    for name in names {
        if matches!(name.as_bytes(), b"." | b"..") {
            continue;
        }
        let child = path.join(OsStr::from_bytes(name.as_bytes()));
        fix_entry(
            &folder,
            name.as_c_str(),
            &child,
            blank_disks,
            file_mode,
            links,
        )?;
    }
    Ok(())
}

/// Set the entry `name` of the folder `parent`, at `path`, to `FOLDER_MODE` and walk it when it
/// is a folder, or to `file_mode` when it is a file, adding it to `links` when it is a symlink.
fn fix_entry<P: ?Sized + NixPath>(
    parent: impl AsFd,
    name: &P,
    path: &Path,
    blank_disks: &Path,
    file_mode: Mode,
    links: &mut Vec<PathBuf>,
) -> Result<()> {
    let parent = parent.as_fd();
    match Dir::openat(parent, name, FOLDER_OPEN_FLAGS, Mode::empty()) {
        Ok(folder) => fix_folder(folder, path, blank_disks, file_mode, links),
        Err(Errno::ELOOP) => {
            links.push(path.to_path_buf());
            Ok(())
        }
        Err(Errno::ENOTDIR) => {
            match fchmodat(parent, name, file_mode, FchmodatFlags::NoFollowSymlink) {
                Ok(()) => Ok(()),
                Err(Errno::EOPNOTSUPP) => {
                    links.push(path.to_path_buf());
                    Ok(())
                }
                Err(error) => Err(error)
                    .with_context(|| format!("Failed to set the mode of {}", path.display())),
            }
        }
        Err(error) => Err(error).with_context(|| format!("Failed to open {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, Permissions};
    use std::os::unix::fs::{PermissionsExt, symlink};

    use tempfile::TempDir;

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o7777
    }

    #[test]
    fn server_file_modes_015_doctor_images_sets_folders_775_blank_disks_400_and_other_files_660() {
        let images = TempDir::new().unwrap();
        let version = images.path().join("alpine_linux/virtual_machine/3.22");
        fs::create_dir_all(&version).unwrap();
        let image = version.join("virtioa.qcow2");
        fs::write(&image, "image").unwrap();
        fs::set_permissions(&image, Permissions::from_mode(0o644)).unwrap();
        let blank_disks = images.path().join(SHERPA_BLANK_DISK_DIR);
        fs::create_dir(&blank_disks).unwrap();
        fs::set_permissions(&blank_disks, Permissions::from_mode(0o700)).unwrap();
        let blank_disk = blank_disks.join("fat32.img");
        fs::write(&blank_disk, "disk").unwrap();
        fs::set_permissions(&blank_disk, Permissions::from_mode(0o660)).unwrap();

        set_image_modes(images.path(), images.path()).unwrap();

        for folder in [images.path(), &version, &blank_disks] {
            assert_eq!(mode(folder), 0o775, "{}", folder.display());
        }
        assert_eq!(mode(&image), 0o660);
        assert_eq!(mode(&blank_disk), 0o400);
        assert_eq!(fs::read(&blank_disk).unwrap(), b"disk");
    }

    #[test]
    fn server_file_modes_020_doctor_images_skips_and_names_a_symlink_and_leaves_its_target_as_it_is()
     {
        let root = TempDir::new().unwrap();
        let outside = root.path().join("outside");
        fs::write(&outside, "secret").unwrap();
        fs::set_permissions(&outside, Permissions::from_mode(0o600)).unwrap();
        let images = root.path().join("images");
        let version = images.join("alpine_linux/virtual_machine/3.22");
        fs::create_dir_all(&version).unwrap();
        let link = version.join("virtioa.qcow2");
        symlink(&outside, &link).unwrap();
        let image = version.join("virtiob.qcow2");
        fs::write(&image, "image").unwrap();
        fs::set_permissions(&image, Permissions::from_mode(0o644)).unwrap();

        let links = set_image_modes(&images, &images).unwrap();

        assert_eq!(links, vec![link]);
        assert_eq!(mode(&outside), 0o600);
        assert_eq!(mode(&image), 0o660);
    }

    #[test]
    fn server_file_modes_021_doctor_images_gives_the_blank_disk_mode_only_in_the_images_folders_blank_disk_folder()
     {
        let images = TempDir::new().unwrap();
        let version = images
            .path()
            .join("alpine_linux/virtual_machine")
            .join(SHERPA_BLANK_DISK_DIR);
        fs::create_dir_all(&version).unwrap();
        let image = version.join("virtioa.qcow2");
        fs::write(&image, "image").unwrap();

        set_image_modes(images.path(), images.path()).unwrap();

        assert_eq!(mode(&image), 0o660);
    }
}
