use std::ffi::{CString, OsStr};
use std::os::fd::AsFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use nix::NixPath;
use nix::dir::Dir;
use nix::errno::Errno;
use nix::fcntl::{AT_FDCWD, AtFlags, OFlag};
use nix::sys::stat::{FchmodatFlags, Mode, fchmod, fchmodat};
use nix::unistd::fchownat;
use tracing::instrument;

use shared::util::term_msg_surround;

use crate::konst::{IMAGE_FILE_MODE, IMAGE_FOLDER_MODE, SHERPA_BLANK_DISK_DIR};
use crate::services::image_store::{ImageOwner, ImagePaths};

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

/// Fix the server's local state: with `images`, the owners and permissions of the node images.
///
/// # Errors
///
/// Fails when the `sherpa` user or the image group cannot be found, or the image owners or
/// permissions cannot be changed.
pub fn doctor(images: bool) -> Result<()> {
    if images {
        term_msg_surround("Fixing node image owners and permissions");
        let paths = ImagePaths::installed();
        let owner = ImageOwner::sherpa(&paths.group)?;
        for link in set_image_modes(&paths.images, &paths.images, owner)? {
            println!("Skipped symlink {}", link.display());
        }
    }
    Ok(())
}

/// Set `path`, the images folder `images` or a folder or file under it, and everything under it
/// to the image modes, and each file to `owner`, without following a symlink, returning the
/// symlinks it skipped.
///
/// # Errors
///
/// Fails when a folder cannot be opened or read, or a mode or an owner cannot be set.
#[instrument(level = "debug", fields(images = %images.display(), path = %path.display()))]
pub(crate) fn set_image_modes(
    images: &Path,
    path: &Path,
    owner: ImageOwner,
) -> Result<Vec<PathBuf>> {
    let mut links = Vec::new();
    let blank_disks = images.join(SHERPA_BLANK_DISK_DIR);
    let file_mode = if path.parent() == Some(blank_disks.as_path()) {
        BLANK_DISK_FILE_MODE
    } else {
        FILE_MODE
    };
    let walk = Walk {
        blank_disks: &blank_disks,
        owner,
    };
    walk.fix_entry(AT_FDCWD, path.as_os_str(), path, file_mode, &mut links)?;
    Ok(links)
}

/// What a walk of the images folder sets: the blank disk folder, whose files get the blank disk
/// mode, and the owner of every file.
struct Walk<'a> {
    blank_disks: &'a Path,
    owner: ImageOwner,
}

impl Walk<'_> {
    /// Set the open `folder` at `path` to `FOLDER_MODE` and its entries to the image modes, the
    /// files of the blank disk folder to the blank disk mode, adding each symlink found to `links`.
    fn fix_folder(
        &self,
        mut folder: Dir,
        path: &Path,
        file_mode: Mode,
        links: &mut Vec<PathBuf>,
    ) -> Result<()> {
        fchmod(&folder, FOLDER_MODE)
            .with_context(|| format!("Failed to set the mode of {}", path.display()))?;
        let file_mode = if path == self.blank_disks {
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
            self.fix_entry(&folder, name.as_c_str(), &child, file_mode, links)?;
        }
        Ok(())
    }

    /// Set the entry `name` of the folder `parent`, at `path`, to `FOLDER_MODE` and walk it when it
    /// is a folder, or to `file_mode` and the walk's owner when it is a file, adding it to `links`
    /// when it is a symlink.
    fn fix_entry<P: ?Sized + NixPath>(
        &self,
        parent: impl AsFd,
        name: &P,
        path: &Path,
        file_mode: Mode,
        links: &mut Vec<PathBuf>,
    ) -> Result<()> {
        let parent = parent.as_fd();
        match Dir::openat(parent, name, FOLDER_OPEN_FLAGS, Mode::empty()) {
            Ok(folder) => self.fix_folder(folder, path, file_mode, links),
            Err(Errno::ELOOP) => {
                links.push(path.to_path_buf());
                Ok(())
            }
            Err(Errno::ENOTDIR) => {
                match fchmodat(parent, name, file_mode, FchmodatFlags::NoFollowSymlink) {
                    Ok(()) => {}
                    Err(Errno::EOPNOTSUPP) => {
                        links.push(path.to_path_buf());
                        return Ok(());
                    }
                    Err(error) => {
                        return Err(error).with_context(|| {
                            format!("Failed to set the mode of {}", path.display())
                        });
                    }
                }
                fchownat(
                    parent,
                    name,
                    self.owner.user,
                    Some(self.owner.group),
                    AtFlags::AT_SYMLINK_NOFOLLOW,
                )
                .with_context(|| format!("Failed to set the owner of {}", path.display()))
            }
            Err(error) => Err(error).with_context(|| format!("Failed to open {}", path.display())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, Permissions};
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

    use nix::unistd::{Gid, Group, User, chown};
    use shared::konst::SHERPA_USERNAME;
    use tempfile::TempDir;

    use crate::konst::IMAGE_GROUP;

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o7777
    }

    /// The image owner of the test process's group, keeping each file's user.
    fn test_owner() -> ImageOwner {
        ImagePaths::of_process("/images").owner().unwrap()
    }

    #[test]
    fn server_file_modes_015_doctor_images_sets_folders_775_blank_disks_400_and_other_files_640() {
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

        set_image_modes(images.path(), images.path(), test_owner()).unwrap();

        for folder in [images.path(), &version, &blank_disks] {
            assert_eq!(mode(folder), 0o775, "{}", folder.display());
        }
        assert_eq!(mode(&image), 0o640);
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

        let links = set_image_modes(&images, &images, test_owner()).unwrap();

        assert_eq!(links, vec![link]);
        assert_eq!(mode(&outside), 0o600);
        assert_eq!(mode(&image), 0o640);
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

        set_image_modes(images.path(), images.path(), test_owner()).unwrap();

        assert_eq!(mode(&image), 0o640);
    }

    #[test]
    fn server_file_modes_022_doctor_images_gives_every_file_the_image_group_and_leaves_folders_groups()
     {
        let images = TempDir::new().unwrap();
        let version = images.path().join("alpine_linux/virtual_machine/3.22");
        fs::create_dir_all(&version).unwrap();
        let image = version.join("virtioa.qcow2");
        fs::write(&image, "image").unwrap();
        let blank_disks = images.path().join(SHERPA_BLANK_DISK_DIR);
        fs::create_dir(&blank_disks).unwrap();
        let blank_disk = blank_disks.join("fat32.img");
        fs::write(&blank_disk, "disk").unwrap();
        let folder_group = fs::metadata(&version).unwrap().gid();
        let owner = test_owner();

        set_image_modes(images.path(), images.path(), owner).unwrap();

        for file in [&image, &blank_disk] {
            assert_eq!(
                Gid::from_raw(fs::metadata(file).unwrap().gid()),
                owner.group,
                "{}",
                file.display()
            );
        }
        assert_eq!(fs::metadata(&version).unwrap().gid(), folder_group);
    }

    #[test]
    #[ignore = "Requires root, the sherpa and libvirt-qemu users and the kvm group"]
    fn server_file_modes_023_doctor_images_gives_an_image_libvirt_left_to_libvirt_qemu_back_to_sherpa_kvm()
     {
        let images = TempDir::new().unwrap();
        let version = images.path().join("alpine_linux/virtual_machine/3.22");
        fs::create_dir_all(&version).unwrap();
        let image = version.join("virtioa.qcow2");
        fs::write(&image, "image").unwrap();
        fs::set_permissions(&image, Permissions::from_mode(0o444)).unwrap();
        let qemu = User::from_name("libvirt-qemu").unwrap().unwrap();
        chown(&image, Some(qemu.uid), Some(qemu.gid)).unwrap();

        set_image_modes(
            images.path(),
            images.path(),
            ImageOwner::sherpa(IMAGE_GROUP).unwrap(),
        )
        .unwrap();

        let metadata = fs::metadata(&image).unwrap();
        let sherpa = User::from_name(SHERPA_USERNAME).unwrap().unwrap();
        let kvm = Group::from_name("kvm").unwrap().unwrap();
        assert_eq!(metadata.uid(), sherpa.uid.as_raw());
        assert_eq!(metadata.gid(), kvm.gid.as_raw());
        assert_eq!(mode(&image), 0o640);
    }
}
