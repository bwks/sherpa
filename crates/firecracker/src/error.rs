use thiserror::Error;

/// Failures of Firecracker microVM operations that callers distinguish by type.
#[derive(Debug, Error)]
pub enum FirecrackerError {
    #[error("Firecracker daemon is not reachable at {socket_path}")]
    DaemonUnavailable { socket_path: String },

    #[error("MicroVM '{id}' not found")]
    NotFound { id: String },

    #[error("MicroVM '{id}' already exists")]
    AlreadyExists { id: String },

    #[error("Invalid microVM identifier '{id}': {reason}")]
    InvalidId { id: String, reason: String },

    #[error(
        "MicroVM '{id}' rootfs cannot be shrunk from {current_bytes} bytes to {requested_gb} GiB"
    )]
    ShrinkRefused {
        id: String,
        current_bytes: u64,
        requested_gb: u16,
    },

    #[error("Firecracker API {method} {path} returned HTTP {status}: {body}")]
    ApiError {
        method: &'static str,
        path: String,
        status: u16,
        body: String,
    },

    #[error("Firecracker daemon error ({code}): {message}")]
    DaemonError { code: String, message: String },
}
