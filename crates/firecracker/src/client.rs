//! Client used by `sherpad` to communicate with `sherpa-firecrackerd` over its UNIX domain socket.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tracing::instrument;

use crate::error::FirecrackerError;
use crate::protocol::{
    DaemonRequest, DaemonResponse, ErrorCode, MicroVmInfo, MicroVmMemory, MicroVmSpec,
    MicroVmState, StopOutcome,
};

/// Connection handle to the host `sherpa-firecrackerd` daemon.
#[derive(Clone, Debug)]
pub struct FirecrackerClient {
    socket_path: PathBuf,
}

impl FirecrackerClient {
    /// Create a client pointing at `socket_path`.
    #[must_use]
    pub fn new(socket_path: impl Into<PathBuf>) -> Self {
        Self {
            socket_path: socket_path.into(),
        }
    }

    /// The daemon socket path.
    #[must_use]
    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    /// Verify that `sherpa-firecrackerd` is reachable and return its reported version.
    ///
    /// # Errors
    ///
    /// Fails when the daemon socket cannot be reached or returns an error.
    #[instrument(level = "debug", skip(self), fields(socket = %self.socket_path.display()))]
    pub async fn ping(&self) -> Result<String> {
        match self.send(&DaemonRequest::Ping).await? {
            DaemonResponse::Pong { version } => Ok(version),
            other => bail!("Unexpected response from sherpa-firecrackerd to Ping: {other:?}"),
        }
    }

    /// Start a jailed Firecracker microVM from `spec`.
    ///
    /// # Errors
    ///
    /// Fails when the daemon cannot be reached, the VM already exists, or launch fails.
    #[instrument(level = "debug", skip(self, spec), fields(id = %spec.id))]
    pub async fn start_vm(&self, spec: MicroVmSpec) -> Result<MicroVmInfo> {
        let request = DaemonRequest::Start {
            spec: Box::new(spec),
        };
        match self.send(&request).await? {
            DaemonResponse::Started { info } => Ok(info),
            other => bail!("Unexpected response from sherpa-firecrackerd to Start: {other:?}"),
        }
    }

    /// Stop a microVM, requesting graceful shutdown via `SendCtrlAltDel` unless `force` is set.
    ///
    /// # Errors
    ///
    /// Fails when the daemon cannot be reached or the stop operation fails.
    #[instrument(level = "debug", skip(self), fields(%id, timeout_secs, force))]
    pub async fn stop_vm(&self, id: &str, timeout_secs: u64, force: bool) -> Result<StopOutcome> {
        let request = DaemonRequest::Stop {
            id: id.to_owned(),
            timeout_secs,
            force,
        };
        match self.send(&request).await? {
            DaemonResponse::Stopped { outcome } => Ok(outcome),
            other => bail!("Unexpected response from sherpa-firecrackerd to Stop: {other:?}"),
        }
    }

    /// Force-stop and remove a microVM, its jail, its TAPs and its runtime state.
    ///
    /// # Errors
    ///
    /// Fails when the daemon cannot be reached or removal fails.
    #[instrument(level = "debug", skip(self), fields(%id))]
    pub async fn destroy_vm(&self, id: &str) -> Result<bool> {
        let request = DaemonRequest::Destroy { id: id.to_owned() };
        match self.send(&request).await? {
            DaemonResponse::Destroyed { removed } => Ok(removed),
            other => bail!("Unexpected response from sherpa-firecrackerd to Destroy: {other:?}"),
        }
    }

    /// Inspect one microVM by identifier.
    ///
    /// # Errors
    ///
    /// Fails when the daemon cannot be reached or returns an error.
    #[instrument(level = "debug", skip(self), fields(%id))]
    pub async fn inspect_vm(&self, id: &str) -> Result<Option<MicroVmInfo>> {
        let request = DaemonRequest::Inspect { id: id.to_owned() };
        match self.send(&request).await? {
            DaemonResponse::Inspected { info } => Ok(info),
            other => bail!("Unexpected response from sherpa-firecrackerd to Inspect: {other:?}"),
        }
    }

    /// List every microVM tracked by `sherpa-firecrackerd`.
    ///
    /// # Errors
    ///
    /// Fails when the daemon cannot be reached or returns an error.
    #[instrument(level = "debug", skip(self))]
    pub async fn list_vms(&self) -> Result<Vec<MicroVmInfo>> {
        match self.send(&DaemonRequest::List).await? {
            DaemonResponse::Listed { vms } => Ok(vms),
            other => bail!("Unexpected response from sherpa-firecrackerd to List: {other:?}"),
        }
    }

    /// List every microVM's memory footprint for host admission accounting.
    ///
    /// # Errors
    ///
    /// Fails when the daemon cannot be reached or returns an error.
    #[instrument(level = "debug", skip(self))]
    pub async fn list_vm_memory(&self) -> Result<Vec<MicroVmMemory>> {
        let vms = self.list_vms().await?;
        Ok(vms
            .into_iter()
            .map(|vm| MicroVmMemory {
                name: vm.id,
                active: vm.state == MicroVmState::Running,
                memory_mib: u64::from(vm.mem_size_mib),
            })
            .collect())
    }

    async fn send(&self, request: &DaemonRequest) -> Result<DaemonResponse> {
        let mut stream = UnixStream::connect(&self.socket_path).await.map_err(|_| {
            FirecrackerError::DaemonUnavailable {
                socket_path: self.socket_path.display().to_string(),
            }
        })?;
        let mut payload =
            serde_json::to_vec(request).context("Failed to encode sherpa-firecrackerd request")?;
        payload.push(b'\n');
        stream
            .write_all(&payload)
            .await
            .context("Failed to send request to sherpa-firecrackerd")?;
        stream
            .flush()
            .await
            .context("Failed to flush request to sherpa-firecrackerd")?;

        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        let read = reader
            .read_line(&mut line)
            .await
            .context("Failed to read response from sherpa-firecrackerd")?;
        if read == 0 {
            bail!("sherpa-firecrackerd closed the connection without replying");
        }
        let response: DaemonResponse = serde_json::from_str(&line)
            .context("Failed to decode response from sherpa-firecrackerd")?;
        if let DaemonResponse::Error { code, message } = response {
            return Err(map_daemon_error(code, message));
        }
        Ok(response)
    }
}

fn map_daemon_error(code: ErrorCode, message: String) -> anyhow::Error {
    match code {
        ErrorCode::NotFound => FirecrackerError::NotFound { id: message }.into(),
        ErrorCode::AlreadyExists => FirecrackerError::AlreadyExists { id: message }.into(),
        ErrorCode::InvalidRequest | ErrorCode::Internal => FirecrackerError::DaemonError {
            code: code.to_string(),
            message,
        }
        .into(),
    }
}
