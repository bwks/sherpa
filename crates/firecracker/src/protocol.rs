use std::fmt;
use std::path::PathBuf;

use serde_derive::{Deserialize, Serialize};

/// A single network interface attached to a Firecracker microVM.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicroVmInterface {
    pub iface_id: String,
    pub host_tap: String,
    pub host_alias: String,
    pub guest_mac: String,
    pub mtu: u16,
    pub bridge: Option<String>,
}

/// Complete specification for launching a Firecracker microVM through `sherpa-firecrackerd`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicroVmSpec {
    pub id: String,
    pub lab_id: String,
    pub node_name: String,
    pub vcpu_count: u8,
    pub mem_size_mib: u16,
    pub kernel_path: PathBuf,
    pub boot_args: String,
    pub rootfs_path: PathBuf,
    pub config_iso_path: Option<PathBuf>,
    pub interfaces: Vec<MicroVmInterface>,
    pub console_socket: PathBuf,
    pub console_group: Option<String>,
}

/// Runtime state of a Firecracker microVM managed by `sherpa-firecrackerd`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MicroVmState {
    Running,
    Stopped,
    Crashed,
}

/// Live or persisted summary of a managed microVM.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicroVmInfo {
    pub id: String,
    pub lab_id: String,
    pub node_name: String,
    pub state: MicroVmState,
    pub mem_size_mib: u16,
    pub vcpu_count: u8,
    pub pid: Option<u32>,
    pub uid: Option<u32>,
    pub console_socket: PathBuf,
}

/// Memory footprint of one microVM for admission accounting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MicroVmMemory {
    pub name: String,
    pub active: bool,
    pub memory_mib: u64,
}

/// How a microVM stop request completed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopOutcome {
    Graceful,
    ForcedAfterTimeout,
    Forced,
    AlreadyStopped,
}

/// Typed error code returned over the `sherpa-firecrackerd` UNIX socket.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    NotFound,
    AlreadyExists,
    InvalidRequest,
    Internal,
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorCode::NotFound => write!(f, "not_found"),
            ErrorCode::AlreadyExists => write!(f, "already_exists"),
            ErrorCode::InvalidRequest => write!(f, "invalid_request"),
            ErrorCode::Internal => write!(f, "internal"),
        }
    }
}

/// Requests sent from `sherpad` to `sherpa-firecrackerd`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum DaemonRequest {
    Ping,
    Start {
        spec: Box<MicroVmSpec>,
    },
    Stop {
        id: String,
        timeout_secs: u64,
        force: bool,
    },
    Destroy {
        id: String,
    },
    Inspect {
        id: String,
    },
    List,
}

/// Responses returned by `sherpa-firecrackerd` to `sherpad`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum DaemonResponse {
    Pong { version: String },
    Started { info: MicroVmInfo },
    Stopped { outcome: StopOutcome },
    Destroyed { removed: bool },
    Inspected { info: Option<MicroVmInfo> },
    Listed { vms: Vec<MicroVmInfo> },
    Error { code: ErrorCode, message: String },
}
