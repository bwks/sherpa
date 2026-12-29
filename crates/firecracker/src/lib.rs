#![deny(clippy::unwrap_used, clippy::expect_used)]
#![cfg_attr(not(test), forbid(unsafe_code))]

pub mod api;
pub mod client;
pub mod console;
pub mod daemon;
pub mod disk;
mod error;
pub mod jailer;
pub mod protocol;

pub use client::FirecrackerClient;
pub use disk::{
    delete_rootfs, is_lab_disk, list_lab_disks, node_rootfs_path, node_seed_iso_path,
    provision_rootfs, resize_rootfs,
};
pub use error::FirecrackerError;
pub use protocol::{
    DaemonRequest, DaemonResponse, ErrorCode, MicroVmInfo, MicroVmInterface, MicroVmMemory,
    MicroVmSpec, MicroVmState, StopOutcome,
};
