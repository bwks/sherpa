//! Placing a VM or unikernel disk image in the images directory so that it is never seen half
//! written.
//!
//! An image file moves through three states, each a type:
//!
//! - [`StagedDisk`]: bytes are written to `<file>.partial` next to the destination. Dropping it
//!   removes the partial file, so an error or a cancelled request leaves nothing behind.
//! - [`PlacedDisk`]: the complete file was renamed onto the destination, which on one filesystem
//!   is atomic: the destination is either the old file, absent, or the whole new one.
//! - recorded: the caller wrote the `node_image` row. If that fails, [`PlacedDisk::discard`] removes
//!   a file this import added; a file it replaced stays, as the old row still names it.
//!
//! A database row therefore always names a complete file. A complete file with no row (left by a
//! crash between the rename and the row) is what the image scan adopts.

use std::fs::{self, DirBuilder, File, Permissions};
use std::io::{self, BufReader, BufWriter};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
#[cfg(test)]
use nix::unistd::getgroups;
use nix::unistd::{Gid, Group, Uid, User, chown};
use shared::data::{NodeKind, NodeModel};
use shared::konst::{SHERPA_IMAGES_PATH, SHERPA_USERNAME};
use tracing::instrument;

use crate::konst::{
    ABOOT_ISO_VERSION, IMAGE_FILE_MODE, IMAGE_FOLDER_MODE, IMAGE_GROUP, SANDBOX_STORE_DIR,
    SHERPA_BLANK_DISK_DIR,
};

/// Suffix of the file an image is written to before it is renamed into place.
const PARTIAL_SUFFIX: &str = ".partial";

/// A kind folder in a model's images folder, `IMAGES/<model>/<kind>/`, where a container's
/// sandbox Docker stores have [`ImageKind::Sandbox`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ImageKind {
    VirtualMachine,
    Unikernel,
    MicroVm,
    Sandbox,
}

impl ImageKind {
    /// Every kind folder.
    pub(crate) const ALL: [ImageKind; 4] = [
        Self::VirtualMachine,
        Self::Unikernel,
        Self::MicroVm,
        Self::Sandbox,
    ];

    /// The kind folder of the disk images of node kind `kind`; `None` for a container.
    pub(crate) fn of(kind: NodeKind) -> Option<Self> {
        match kind {
            NodeKind::VirtualMachine => Some(Self::VirtualMachine),
            NodeKind::Unikernel => Some(Self::Unikernel),
            NodeKind::MicroVm => Some(Self::MicroVm),
            NodeKind::Container => None,
        }
    }

    /// The name of the kind folder.
    pub(crate) fn folder(self) -> &'static str {
        match self {
            Self::VirtualMachine => "virtual_machine",
            Self::Unikernel => "unikernel",
            Self::MicroVm => "micro_vm",
            Self::Sandbox => SANDBOX_STORE_DIR,
        }
    }
}

/// Who owns a file under the images folder: its user, kept as it is when `None`, and its group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ImageOwner {
    pub(crate) user: Option<Uid>,
    pub(crate) group: Gid,
}

impl ImageOwner {
    /// The `sherpa` user and the group `group`.
    ///
    /// # Errors
    ///
    /// Fails when the user or the group cannot be looked up or does not exist.
    pub(crate) fn sherpa(group: &str) -> Result<Self> {
        let user = User::from_name(SHERPA_USERNAME)
            .with_context(|| format!("Cannot look up user '{SHERPA_USERNAME}'"))?
            .with_context(|| format!("User '{SHERPA_USERNAME}' does not exist"))?;
        Ok(Self {
            user: Some(user.uid),
            group: group_id(group)?,
        })
    }

    /// Give `path` this owner.
    ///
    /// # Errors
    ///
    /// Fails when the owner cannot be changed.
    pub(crate) fn apply(self, path: &Path) -> Result<()> {
        chown(path, self.user, Some(self.group))
            .with_context(|| format!("Failed to set the owner of {}", path.display()))
    }
}

/// The ID of group `name`.
fn group_id(name: &str) -> Result<Gid> {
    Ok(Group::from_name(name)
        .with_context(|| format!("Cannot look up group '{name}'"))?
        .with_context(|| format!("Group '{name}' does not exist"))?
        .gid)
}

/// Where images live. The lab disks built on them are found through libvirt
/// ([`BackedVolumes`](crate::services::image_lifecycle::BackedVolumes)).
#[derive(Debug, Clone)]
pub(crate) struct ImagePaths {
    pub images: PathBuf,
    pub group: String,
}

impl ImagePaths {
    /// The paths of an installed server.
    pub(crate) fn installed() -> Self {
        Self::at(SHERPA_IMAGES_PATH)
    }

    /// The paths of the images folder `images`, whose files have group [`IMAGE_GROUP`].
    pub(crate) fn at(images: impl Into<PathBuf>) -> Self {
        Self {
            images: images.into(),
            group: IMAGE_GROUP.to_owned(),
        }
    }

    /// The paths of the images folder `images`, whose files get a group of the test process
    /// other than its effective group, the group a new file has, so a test sees the change.
    #[cfg(test)]
    pub(crate) fn of_process(images: impl Into<PathBuf>) -> Self {
        let group = getgroups()
            .unwrap()
            .into_iter()
            .find(|group| *group != Gid::effective())
            .expect("the test user is in a group besides its own");
        Self {
            images: images.into(),
            group: Group::from_gid(group).unwrap().unwrap().name,
        }
    }

    /// The owner sherpad gives a file it writes to the images folder: the image group, keeping
    /// the file's user.
    ///
    /// # Errors
    ///
    /// Fails when the group cannot be looked up or does not exist.
    pub(crate) fn owner(&self) -> Result<ImageOwner> {
        Ok(ImageOwner {
            user: None,
            group: group_id(&self.group)?,
        })
    }

    /// The folder of one kind of a model's images: `IMAGES/<model>/<kind>`.
    pub(crate) fn kind_dir(&self, model: NodeModel, kind: ImageKind) -> PathBuf {
        self.images.join(model.to_string()).join(kind.folder())
    }

    /// The folder of one image version: `IMAGES/<model>/<kind>/<version>`.
    pub(crate) fn version_dir(&self, model: NodeModel, kind: ImageKind, version: &str) -> PathBuf {
        self.kind_dir(model, kind).join(version)
    }

    /// The folder of one image version of node kind `kind`, failing for a container, whose image
    /// is in Docker.
    pub(crate) fn disk_version_dir(
        &self,
        model: NodeModel,
        kind: NodeKind,
        version: &str,
    ) -> Result<PathBuf> {
        let kind = ImageKind::of(kind)
            .with_context(|| format!("A {model} {kind} image is in Docker, not a file"))?;
        Ok(self.version_dir(model, kind, version))
    }

    /// The Aboot ISO that `arista_eos` VMs boot from.
    pub(crate) fn aboot_iso(&self, file: &str) -> PathBuf {
        self.version_dir(
            NodeModel::AristaEos,
            ImageKind::VirtualMachine,
            ABOOT_ISO_VERSION,
        )
        .join(file)
    }

    /// A blank disk template.
    pub(crate) fn blank_disk(&self, file: &str) -> PathBuf {
        self.images.join(SHERPA_BLANK_DISK_DIR).join(file)
    }

    /// Make `folder` and each missing folder between it and the images folder with
    /// `IMAGE_FOLDER_MODE`, leaving the folders that are there as they are.
    #[instrument(level = "debug", skip(self), fields(folder = %folder.display()))]
    pub(crate) fn make_folder(&self, folder: &Path) -> Result<()> {
        let relative = folder.strip_prefix(&self.images).with_context(|| {
            format!(
                "{} is not in the images folder {}",
                folder.display(),
                self.images.display()
            )
        })?;
        let mut path = self.images.clone();
        for name in relative {
            path.push(name);
            match DirBuilder::new().mode(IMAGE_FOLDER_MODE).create(&path) {
                Ok(()) => fs::set_permissions(&path, Permissions::from_mode(IMAGE_FOLDER_MODE))
                    .with_context(|| format!("Failed to set the mode of {}", path.display()))?,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists && path.is_dir() => {}
                Err(error) => {
                    return Err(error)
                        .with_context(|| format!("Failed to create {}", path.display()));
                }
            }
        }
        Ok(())
    }
}

/// Remove the folder `dir` when it is empty, logging any failure but its not being empty or
/// gone, and return whether it was removed.
#[instrument(level = "debug")]
pub(crate) fn remove_empty_folder(dir: &Path) -> bool {
    match fs::remove_dir(dir) {
        Ok(()) => {
            tracing::debug!(path = %dir.display(), "Empty image folder removed");
            true
        }
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
            ) =>
        {
            false
        }
        Err(error) => {
            tracing::warn!(path = %dir.display(), %error, "Failed to remove an empty image folder");
            false
        }
    }
}

/// What an import or a download does about the file already at its destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExistingDisk {
    Absent,
    Same,
    Different,
}

impl ExistingDisk {
    /// Compare the file at the destination, if any, with the source by size. A source whose size
    /// is not known never matches.
    pub(crate) fn compare(source_len: Option<u64>, existing_len: Option<u64>) -> Self {
        match (source_len, existing_len) {
            (_, None) => Self::Absent,
            (Some(source), Some(existing)) if source == existing => Self::Same,
            (_, Some(_)) => Self::Different,
        }
    }
}

/// An image being written to `<destination>.partial`. Dropped without [`place`](Self::place), it
/// removes the partial file.
#[derive(Debug)]
pub(crate) struct StagedDisk {
    partial: PathBuf,
    destination: PathBuf,
}

impl StagedDisk {
    /// Stage an image for `destination`. Its directory must exist.
    pub(crate) fn new(destination: &Path) -> Self {
        let mut partial = destination.as_os_str().to_owned();
        partial.push(PARTIAL_SUFFIX);
        Self {
            partial: PathBuf::from(partial),
            destination: destination.to_owned(),
        }
    }

    /// The file the image's bytes are written to.
    pub(crate) fn partial_path(&self) -> &Path {
        &self.partial
    }

    /// Copy `source` into the partial file, flush it to disk, and check that every byte arrived.
    /// It blocks, so async callers run it with `spawn_blocking`.
    ///
    /// # Errors
    ///
    /// Fails when the source cannot be read, the partial file cannot be written, or the copy is
    /// shorter or longer than the source.
    #[instrument(level = "debug", skip(self), fields(partial = %self.partial.display()))]
    pub(crate) fn copy_from(&self, source: &Path) -> Result<u64> {
        let source_file = File::open(source)
            .with_context(|| format!("Failed to open source image {}", source.display()))?;
        let expected = source_file
            .metadata()
            .with_context(|| format!("Failed to read the size of {}", source.display()))?
            .len();
        let partial = File::create(&self.partial)
            .with_context(|| format!("Failed to create {}", self.partial.display()))?;
        let mut writer = BufWriter::new(partial);
        let copied = io::copy(&mut BufReader::new(source_file), &mut writer)
            .with_context(|| format!("Failed to copy {}", source.display()))?;
        let partial = writer
            .into_inner()
            .map_err(io::IntoInnerError::into_error)
            .context("Failed to flush the image copy")?;
        partial
            .sync_all()
            .context("Failed to write the image copy to disk")?;
        if copied != expected {
            bail!(
                "Copied {copied} of {expected} bytes from {}; the source changed during the copy",
                source.display()
            );
        }
        Ok(copied)
    }

    /// Give the complete partial file `owner` and `IMAGE_FILE_MODE`, rename it onto the
    /// destination and make the rename durable.
    ///
    /// # Errors
    ///
    /// Fails when the owner or the mode cannot be set or the rename or the directory sync fails;
    /// the partial file is then removed.
    #[instrument(level = "debug", skip(self), fields(destination = %self.destination.display()))]
    pub(crate) fn place(self, owner: ImageOwner) -> Result<PlacedDisk> {
        owner.apply(&self.partial)?;
        fs::set_permissions(&self.partial, Permissions::from_mode(IMAGE_FILE_MODE))
            .with_context(|| format!("Failed to set the mode of {}", self.partial.display()))?;
        let replaced = self.destination.exists();
        fs::rename(&self.partial, &self.destination).with_context(|| {
            format!(
                "Failed to move {} to {}",
                self.partial.display(),
                self.destination.display()
            )
        })?;
        if let Some(directory) = self.destination.parent() {
            File::open(directory)
                .and_then(|directory| directory.sync_all())
                .with_context(|| format!("Failed to sync directory {}", directory.display()))?;
        }
        Ok(PlacedDisk {
            path: self.destination.clone(),
            replaced,
        })
    }
}

impl Drop for StagedDisk {
    fn drop(&mut self) {
        match fs::remove_file(&self.partial) {
            Ok(()) => tracing::debug!(path = %self.partial.display(), "Removed incomplete image"),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                tracing::warn!(path = %self.partial.display(), %error, "Failed to remove incomplete image");
            }
        }
    }
}

/// A complete image renamed into place, not yet recorded in the database.
#[derive(Debug)]
#[must_use = "an image placed but not recorded must be kept or discarded"]
pub(crate) struct PlacedDisk {
    path: PathBuf,
    replaced: bool,
}

impl PlacedDisk {
    /// Where the image is.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// The row could not be written: remove the file if this import added it. A file that
    /// replaced another stays, since a row may already name it and it is complete.
    #[instrument(level = "debug", skip(self), fields(path = %self.path.display()))]
    pub(crate) fn discard(self) {
        if self.replaced {
            return;
        }
        if let Err(error) = fs::remove_file(&self.path) {
            tracing::warn!(path = %self.path.display(), %error, "Failed to remove unrecorded image");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn entries(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn image_layout_001_each_image_file_is_in_its_models_kind_folder() {
        let paths = ImagePaths::at("/images");
        let cases = [
            (
                paths.version_dir(NodeModel::AristaEos, ImageKind::VirtualMachine, "4.35.3F"),
                "/images/arista_eos/virtual_machine/4.35.3F",
            ),
            (
                paths.version_dir(NodeModel::Generic, ImageKind::Unikernel, "1.0"),
                "/images/generic/unikernel/1.0",
            ),
            (
                paths.version_dir(NodeModel::UbuntuLinux, ImageKind::MicroVm, "26.04"),
                "/images/ubuntu_linux/micro_vm/26.04",
            ),
            (
                paths.version_dir(NodeModel::FirecrackerKernel, ImageKind::MicroVm, "6.18.71"),
                "/images/firecracker_kernel/micro_vm/6.18.71",
            ),
            (
                paths.version_dir(NodeModel::AristaEos, ImageKind::Sandbox, "4.35.0F"),
                "/images/arista_eos/sandbox/4.35.0F",
            ),
            (
                paths.aboot_iso("aboot.iso"),
                "/images/arista_eos/virtual_machine/aboot_iso/aboot.iso",
            ),
            (
                paths.blank_disk("fat32.img"),
                "/images/blank_disk/fat32.img",
            ),
        ];
        for (path, expected) in cases {
            assert_eq!(path, Path::new(expected));
        }
        assert!(
            paths
                .disk_version_dir(NodeModel::AristaEos, NodeKind::Container, "4.35.0F")
                .is_err()
        );
    }

    #[test]
    fn image_import_006_the_image_is_at_its_path_only_once_it_is_whole() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("source.qcow2");
        fs::write(&source, b"image bytes").unwrap();
        let destination = dir.path().join("virtioa.qcow2");

        let staged = StagedDisk::new(&destination);
        assert_eq!(staged.copy_from(&source).unwrap(), 11);
        assert!(!destination.exists(), "visible before it was placed");

        let placed = staged
            .place(ImagePaths::of_process(dir.path()).owner().unwrap())
            .unwrap();
        assert_eq!(placed.path(), destination);
        assert_eq!(fs::read(&destination).unwrap(), b"image bytes");
        assert_eq!(entries(dir.path()), ["source.qcow2", "virtioa.qcow2"]);
    }

    #[test]
    fn image_import_007_an_interrupted_import_leaves_no_partial_file() {
        let dir = tempdir().unwrap();
        let destination = dir.path().join("virtioa.qcow2");
        let staged = StagedDisk::new(&destination);
        fs::write(staged.partial_path(), b"half an im").unwrap();

        drop(staged);

        assert_eq!(entries(dir.path()), Vec::<String>::new());
    }

    #[test]
    fn image_import_005_a_replaced_file_whose_record_cannot_be_written_is_kept() {
        let dir = tempdir().unwrap();
        let destination = dir.path().join("virtioa.qcow2");
        fs::write(&destination, b"trunc").unwrap();
        let staged = StagedDisk::new(&destination);
        fs::write(staged.partial_path(), b"whole image").unwrap();

        staged
            .place(ImagePaths::of_process(dir.path()).owner().unwrap())
            .unwrap()
            .discard();

        assert_eq!(fs::read(&destination).unwrap(), b"whole image");
    }
}
