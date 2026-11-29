//! The move at start of each image version folder from `IMAGES/<model>/<version>/` into its
//! kind folder, `IMAGES/<model>/<kind>/<version>/`, by rename only.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

use anyhow::{Context, Result};
use db::Database;
use shared::data::{NodeKind, NodeModel};
use shared::util::image_filename;
use tracing::instrument;

use crate::konst::{ABOOT_ISO_VERSION, SHERPA_BLANK_DISK_DIR};
use crate::services::image_store::{ImageKind, ImagePaths};

/// The disk kinds recorded for each model and version, each with its file's name.
type RecordedKinds = HashMap<(NodeModel, String), Vec<(ImageKind, &'static str)>>;

/// What one start's move did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct FolderMove {
    pub(crate) moved: usize,
    pub(crate) left: usize,
}

impl FolderMove {
    /// Count one folder or file as moved, or as left where it is.
    fn count(&mut self, moved: bool) {
        if moved {
            self.moved += 1;
        } else {
            self.left += 1;
        }
    }
}

/// Move each version folder directly in a model folder into the kind folder its `node_image`
/// rows name, leaving and logging what has no row, is unknown or would replace something.
///
/// # Errors
///
/// Fails when the image rows cannot be read or the images folder cannot be listed.
#[instrument(skip(db, paths), fields(images = %paths.images.display()))]
pub(crate) async fn move_image_folders(db: &Database, paths: &ImagePaths) -> Result<FolderMove> {
    let mut recorded = RecordedKinds::new();
    for image in db::list_node_images(db)
        .await
        .context("Failed to read the image records")?
    {
        if let (Some(kind), Some(file)) =
            (ImageKind::of(image.kind()), image_filename(&image.settings))
        {
            recorded
                .entry((image.model, image.version))
                .or_default()
                .push((kind, file));
        }
    }
    let mut result = FolderMove::default();
    let entries = match fs::read_dir(&paths.images) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(result),
        Err(error) => {
            return Err(error)
                .with_context(|| format!("Failed to list {}", paths.images.display()));
        }
    };
    for entry in entries {
        let entry = entry.with_context(|| format!("Failed to list {}", paths.images.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_dir = entry.file_type().is_ok_and(|kind| kind.is_dir());
        match name.parse::<NodeModel>() {
            Ok(model) if is_dir => move_model(paths, model, &recorded, &mut result)?,
            _ if is_dir && name == SHERPA_BLANK_DISK_DIR => {}
            _ => {
                tracing::warn!(path = %entry.path().display(), "Not a model's image folder; left as it is");
                result.left += 1;
            }
        }
    }
    if result.moved > 0 {
        tracing::info!(
            moved = result.moved,
            left = result.left,
            "Moved image folders into their kind folders"
        );
    }
    Ok(result)
}

/// Move the version folders and the Aboot ISO folder of `model`'s folder into its kind folders.
fn move_model(
    paths: &ImagePaths,
    model: NodeModel,
    recorded: &RecordedKinds,
    result: &mut FolderMove,
) -> Result<()> {
    let model_dir = paths.images.join(model.to_string());
    let entries = fs::read_dir(&model_dir)
        .with_context(|| format!("Failed to list {}", model_dir.display()))?;
    for entry in entries {
        let entry = entry.with_context(|| format!("Failed to list {}", model_dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if ImageKind::ALL.iter().any(|kind| kind.folder() == name) {
            continue;
        }
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            tracing::warn!(path = %path.display(), "Not an image version folder; left as it is");
            result.left += 1;
            continue;
        }
        if name == ABOOT_ISO_VERSION && model.kinds().contains(&NodeKind::VirtualMachine) {
            let destination = paths.version_dir(model, ImageKind::VirtualMachine, &name);
            result.count(rename_into(
                paths,
                model,
                ImageKind::VirtualMachine,
                &path,
                &destination,
            ));
            continue;
        }
        match recorded
            .get(&(model, name.clone()))
            .map_or(&[][..], Vec::as_slice)
        {
            [] => {
                tracing::warn!(
                    path = %path.display(),
                    "No VM or unikernel image is recorded for this version folder; left as it is. \
                     Move it into its kind folder, such as {}, and run `sherpa server image scan`",
                    paths
                        .version_dir(model, ImageKind::VirtualMachine, &name)
                        .display()
                );
                result.left += 1;
            }
            [(kind, _)] => {
                let destination = paths.version_dir(model, *kind, &name);
                result.count(rename_into(paths, model, *kind, &path, &destination));
            }
            kinds => split_version(paths, model, &name, &path, kinds, result),
        }
    }
    Ok(())
}

/// Move each recorded image's file of the version folder `path`, recorded as more than one kind,
/// into its own kind's version folder, then remove `path` once empty.
fn split_version(
    paths: &ImagePaths,
    model: NodeModel,
    version: &str,
    path: &Path,
    kinds: &[(ImageKind, &'static str)],
    result: &mut FolderMove,
) {
    for &(kind, file) in kinds {
        let source = path.join(file);
        if !source.exists() {
            continue;
        }
        let folder = paths.version_dir(model, kind, version);
        if let Err(error) = paths.make_folder(&folder) {
            tracing::warn!(path = %folder.display(), error = %format!("{error:#}"), "Cannot make the version folder; the image is left as it is");
            result.left += 1;
            continue;
        }
        result.count(rename_into(paths, model, kind, &source, &folder.join(file)));
    }
    if let Err(error) = fs::remove_dir(path) {
        tracing::warn!(path = %path.display(), %error, "The version folder still holds files of no image; left as it is");
        result.left += 1;
    }
}

/// Rename `source` onto `destination`, which is never replaced, in `model`'s `kind` folder, made
/// when missing, returning whether it moved.
fn rename_into(
    paths: &ImagePaths,
    model: NodeModel,
    kind: ImageKind,
    source: &Path,
    destination: &Path,
) -> bool {
    let kind_dir = paths.kind_dir(model, kind);
    if let Err(error) = paths.make_folder(&kind_dir) {
        tracing::warn!(path = %kind_dir.display(), error = %format!("{error:#}"), "Cannot make the kind folder; the image is left as it is");
        return false;
    }
    if destination.symlink_metadata().is_ok() {
        tracing::warn!(
            path = %source.display(),
            destination = %destination.display(),
            "The destination is already there; the image is left as it is"
        );
        return false;
    }
    match fs::rename(source, destination) {
        Ok(()) => {
            tracing::info!(from = %source.display(), to = %destination.display(), "Moved an image into its kind folder");
            true
        }
        Err(error) => {
            tracing::warn!(path = %source.display(), %error, "Cannot move the image; left as it is");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs::Permissions;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
    use std::path::PathBuf;

    use db::DefaultRequest;
    use shared::data::ModelKind;
    use shared::konst::{UNIKERNEL_DISK_FILENAME, UNIKERNEL_KERNEL_FILENAME, VM_DISK_FILENAME};
    use tempfile::TempDir;
    use tokio::runtime::Builder;

    use super::*;
    use crate::konst::IMAGE_FOLDER_MODE;
    use crate::log_capture::capture_log;
    use crate::umask_child::under_umask;

    /// A database with a row of each model, kind and version of `rows`.
    async fn database(rows: &[(NodeModel, NodeKind, &str)]) -> Database {
        let db = db::open_in_memory().await.unwrap();
        db::apply_schema(&db).await.unwrap();
        for &(model, kind, version) in rows {
            let mut image = ModelKind::new(model, Some(kind)).unwrap().node_config();
            version.clone_into(&mut image.version);
            db::upsert_node_image(&db, image, DefaultRequest::Keep)
                .await
                .unwrap();
        }
        db
    }

    /// Write `contents` to `path` under `root`, making its folders.
    fn place(root: &Path, path: &str, contents: &str) -> PathBuf {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, contents).unwrap();
        file
    }

    /// Every file and folder under `root`, relative to it, sorted.
    fn tree(root: &Path) -> Vec<String> {
        fn walk(root: &Path, dir: &Path, found: &mut Vec<String>) {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                found.push(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                );
                if path.is_dir() && !path.is_symlink() {
                    walk(root, &path, found);
                }
            }
        }
        let mut found = Vec::new();
        walk(root, root, &mut found);
        found.sort();
        found
    }

    /// Run the move of the images folder `root` against the rows `rows`, returning what it did
    /// and its log.
    fn run_move(root: &Path, rows: &[(NodeModel, NodeKind, &str)]) -> (FolderMove, String) {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        let db = runtime.block_on(database(rows));
        capture_log(|| {
            runtime
                .block_on(move_image_folders(&db, &ImagePaths::at(root)))
                .unwrap()
        })
    }

    #[test]
    fn image_kind_folders_001_a_vm_and_a_unikernel_version_folder_move_by_rename_into_their_kind_folders()
     {
        let images = TempDir::new().unwrap();
        let root = images.path();
        let vm = place(root, "ubuntu_linux/24.04/virtioa.qcow2", "vm");
        place(root, "ubuntu_linux/24.04/notes.txt", "mine");
        let unikernel = place(root, "nanos_unikernel/0.1/disk.qcow2", "unikernel");
        let vm_folder = root.join("ubuntu_linux/24.04");
        fs::set_permissions(&vm_folder, Permissions::from_mode(0o750)).unwrap();
        let inodes = [
            vm.metadata().unwrap().ino(),
            unikernel.metadata().unwrap().ino(),
        ];

        let (moved, _) = run_move(
            root,
            &[
                (NodeModel::UbuntuLinux, NodeKind::VirtualMachine, "24.04"),
                (NodeModel::NanosUnikernel, NodeKind::Unikernel, "0.1"),
            ],
        );

        assert_eq!(moved, FolderMove { moved: 2, left: 0 });
        assert_eq!(
            tree(root),
            [
                "nanos_unikernel",
                "nanos_unikernel/unikernel",
                "nanos_unikernel/unikernel/0.1",
                "nanos_unikernel/unikernel/0.1/disk.qcow2",
                "ubuntu_linux",
                "ubuntu_linux/virtual_machine",
                "ubuntu_linux/virtual_machine/24.04",
                "ubuntu_linux/virtual_machine/24.04/notes.txt",
                "ubuntu_linux/virtual_machine/24.04/virtioa.qcow2",
            ]
        );
        let moved_vm = root.join("ubuntu_linux/virtual_machine/24.04");
        assert_eq!(
            fs::metadata(&moved_vm).unwrap().permissions().mode() & 0o7777,
            0o750
        );
        assert_eq!(
            [
                moved_vm.join(VM_DISK_FILENAME).metadata().unwrap().ino(),
                root.join("nanos_unikernel/unikernel/0.1/disk.qcow2")
                    .metadata()
                    .unwrap()
                    .ino()
            ],
            inodes
        );
    }

    #[test]
    fn image_kind_folders_002_a_version_recorded_as_a_vm_and_a_unikernel_has_each_file_moved_into_its_kind_folder()
     {
        let images = TempDir::new().unwrap();
        let root = images.path();
        place(root, "generic/1.0/virtioa.qcow2", "vm");
        place(root, "generic/1.0/kernel.elf", "kernel");
        place(root, "generic/1.0/disk.qcow2", "disk");

        let (moved, _) = run_move(
            root,
            &[
                (NodeModel::Generic, NodeKind::VirtualMachine, "1.0"),
                (NodeModel::Generic, NodeKind::Unikernel, "1.0"),
            ],
        );

        let unikernel_file = image_filename(
            &ModelKind::new(NodeModel::Generic, Some(NodeKind::Unikernel))
                .unwrap()
                .node_config()
                .settings,
        )
        .unwrap();
        let other = [UNIKERNEL_KERNEL_FILENAME, UNIKERNEL_DISK_FILENAME]
            .into_iter()
            .find(|file| *file != unikernel_file)
            .unwrap();
        assert_eq!(moved, FolderMove { moved: 2, left: 1 });
        assert_eq!(
            fs::read_to_string(root.join("generic/virtual_machine/1.0/virtioa.qcow2")).unwrap(),
            "vm"
        );
        assert!(
            root.join("generic/unikernel/1.0")
                .join(unikernel_file)
                .is_file()
        );
        assert!(
            root.join("generic/1.0").join(other).is_file(),
            "a file of no image moved"
        );
    }

    #[test]
    fn image_kind_folders_003_the_aboot_iso_folder_moves_into_the_arista_eos_vm_folder() {
        let images = TempDir::new().unwrap();
        let root = images.path();
        place(root, "arista_eos/aboot_iso/aboot.iso", "aboot");
        place(root, "arista_eos/4.35.3F/virtioa.qcow2", "veos");

        let (moved, _) = run_move(
            root,
            &[(NodeModel::AristaEos, NodeKind::VirtualMachine, "4.35.3F")],
        );

        assert_eq!(moved, FolderMove { moved: 2, left: 0 });
        assert_eq!(
            fs::read_to_string(root.join("arista_eos/virtual_machine/aboot_iso/aboot.iso"))
                .unwrap(),
            "aboot"
        );
        assert!(!root.join("arista_eos/aboot_iso").exists());
    }

    #[test]
    fn image_kind_folders_004_blank_disks_sandbox_stores_and_kind_folders_are_left_as_they_are() {
        let images = TempDir::new().unwrap();
        let root = images.path();
        place(root, "blank_disk/fat32.img", "blank");
        place(root, "arista_eos/sandbox/4.35.0F/virtiob.qcow2", "store");
        place(
            root,
            "arista_eos/virtual_machine/4.35.3F/virtioa.qcow2",
            "veos",
        );
        let before = tree(root);

        let (moved, log) = run_move(
            root,
            &[
                (NodeModel::AristaEos, NodeKind::VirtualMachine, "4.35.3F"),
                (NodeModel::AristaEos, NodeKind::Container, "4.35.0F"),
            ],
        );

        assert_eq!(moved, FolderMove::default());
        assert_eq!(tree(root), before);
        assert!(!log.contains("WARN"), "{log}");
    }

    #[test]
    fn image_kind_folders_005_a_version_folder_with_no_vm_or_unikernel_record_is_left_and_logged() {
        let images = TempDir::new().unwrap();
        let root = images.path();
        place(root, "alpine_linux/3.22/virtioa.qcow2", "unrecorded");
        place(root, "sonic_linux/202505/notes.txt", "container version");
        let before = tree(root);

        let (moved, log) = run_move(
            root,
            &[(NodeModel::SonicLinux, NodeKind::Container, "202505")],
        );

        assert_eq!(moved, FolderMove { moved: 0, left: 2 });
        assert_eq!(tree(root), before);
        for folder in ["alpine_linux/3.22", "sonic_linux/202505"] {
            assert!(
                log.contains(&root.join(folder).display().to_string()),
                "{folder}: {log}"
            );
        }
        assert!(
            log.contains("No VM or unikernel image is recorded"),
            "{log}"
        );
    }

    #[test]
    fn image_kind_folders_006_an_unknown_entry_is_left_and_logged() {
        let images = TempDir::new().unwrap();
        let root = images.path();
        place(root, "ubuntu_linux/readme.txt", "mine");
        place(root, "not_a_model/1/virtioa.qcow2", "mine");
        place(root, "stray.qcow2", "mine");
        place(root, "elsewhere/24.04/virtioa.qcow2", "linked");
        symlink(
            root.join("elsewhere/24.04"),
            root.join("ubuntu_linux/24.04"),
        )
        .unwrap();
        let before = tree(root);

        let (moved, log) = run_move(
            root,
            &[(NodeModel::UbuntuLinux, NodeKind::VirtualMachine, "24.04")],
        );

        assert_eq!(moved, FolderMove { moved: 0, left: 5 });
        assert_eq!(tree(root), before);
        for entry in [
            "ubuntu_linux/readme.txt",
            "ubuntu_linux/24.04",
            "not_a_model",
            "stray.qcow2",
            "elsewhere",
        ] {
            assert!(
                log.contains(&root.join(entry).display().to_string()),
                "{entry}: {log}"
            );
        }
    }

    #[test]
    fn image_kind_folders_007_a_folder_whose_destination_is_there_is_left_and_neither_is_changed() {
        let images = TempDir::new().unwrap();
        let root = images.path();
        place(root, "ubuntu_linux/24.04/virtioa.qcow2", "old");
        place(
            root,
            "ubuntu_linux/virtual_machine/24.04/virtioa.qcow2",
            "new",
        );

        let (moved, log) = run_move(
            root,
            &[(NodeModel::UbuntuLinux, NodeKind::VirtualMachine, "24.04")],
        );

        assert_eq!(moved, FolderMove { moved: 0, left: 1 });
        assert_eq!(
            fs::read_to_string(root.join("ubuntu_linux/24.04/virtioa.qcow2")).unwrap(),
            "old"
        );
        assert_eq!(
            fs::read_to_string(root.join("ubuntu_linux/virtual_machine/24.04/virtioa.qcow2"))
                .unwrap(),
            "new"
        );
        assert!(log.contains("already there"), "{log}");
    }

    #[test]
    fn image_kind_folders_008_a_second_start_moves_nothing() {
        let images = TempDir::new().unwrap();
        let root = images.path();
        place(root, "ubuntu_linux/24.04/virtioa.qcow2", "vm");
        place(root, "arista_eos/aboot_iso/aboot.iso", "aboot");
        let rows = [(NodeModel::UbuntuLinux, NodeKind::VirtualMachine, "24.04")];
        run_move(root, &rows);
        let after_first = tree(root);

        let (moved, log) = run_move(root, &rows);

        assert_eq!(moved, FolderMove::default());
        assert_eq!(tree(root), after_first);
        assert!(!log.contains("Moved"), "{log}");
    }

    #[test]
    fn image_kind_folders_010_each_folder_the_move_makes_is_775_under_any_umask() {
        if !under_umask(
            module_path!(),
            "image_kind_folders_010_each_folder_the_move_makes_is_775_under_any_umask",
            0o077,
        ) {
            return;
        }
        let images = TempDir::new().unwrap();
        let root = images.path();
        place(root, "ubuntu_linux/24.04/virtioa.qcow2", "vm");
        place(root, "generic/1.0/virtioa.qcow2", "vm");
        place(root, "generic/1.0/kernel.elf", "kernel");
        place(root, "generic/1.0/disk.qcow2", "disk");
        place(root, "arista_eos/aboot_iso/aboot.iso", "aboot");

        run_move(
            root,
            &[
                (NodeModel::UbuntuLinux, NodeKind::VirtualMachine, "24.04"),
                (NodeModel::Generic, NodeKind::VirtualMachine, "1.0"),
                (NodeModel::Generic, NodeKind::Unikernel, "1.0"),
            ],
        );

        for folder in [
            "ubuntu_linux/virtual_machine",
            "generic/virtual_machine",
            "generic/virtual_machine/1.0",
            "generic/unikernel",
            "generic/unikernel/1.0",
            "arista_eos/virtual_machine",
        ] {
            let mode = fs::metadata(root.join(folder))
                .unwrap()
                .permissions()
                .mode()
                & 0o7777;
            assert_eq!(mode, IMAGE_FOLDER_MODE, "{folder}: {mode:o}");
        }
    }
}
