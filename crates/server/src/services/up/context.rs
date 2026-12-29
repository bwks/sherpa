//! What every phase of `up` works with.

use std::sync::Arc;

use bollard::Docker;
use firecracker::FirecrackerClient;

use crate::daemon::sandbox_disks::SandboxDiskLocks;
use crate::services::progress::ProgressSender;

use db::Database;
use libvirt::{Qemu, QemuConnection};
use shared::data::Config;

/// The lab being built, the server's connections, and where progress goes. Every phase takes
/// it; what one phase makes for the next is passed explicitly.
pub(super) struct LabBuild<'a> {
    pub(super) lab_id: &'a str,
    pub(super) lab_dir: &'a str,
    pub(super) db: &'a Database,
    pub(super) docker_conn: &'a Arc<Docker>,
    pub(super) qemu_conn: &'a Arc<QemuConnection>,
    pub(super) qemu: &'a Arc<Qemu>,
    pub(super) firecracker: &'a Arc<FirecrackerClient>,
    pub(super) config: &'a Config,
    pub(super) sandbox_disk_locks: &'a SandboxDiskLocks,
    pub(super) progress: &'a ProgressSender,
}
