//! Minimal HTTP/1.1-over-UNIX-socket client for Firecracker's local REST API.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_derive::{Deserialize, Serialize as DeriveSerialize};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tracing::instrument;

use crate::error::FirecrackerError;

const MAX_RESPONSE_BODY_BYTES: usize = 1024 * 1024;

/// `PUT /boot-source` payload.
#[derive(Clone, Debug, PartialEq, Eq, DeriveSerialize, Deserialize)]
pub struct BootSource {
    pub kernel_image_path: String,
    pub boot_args: String,
}

/// `PUT /drives/{drive_id}` payload.
#[derive(Clone, Debug, PartialEq, Eq, DeriveSerialize, Deserialize)]
pub struct Drive {
    pub drive_id: String,
    pub path_on_host: String,
    pub is_root_device: bool,
    pub is_read_only: bool,
}

/// `PUT /network-interfaces/{iface_id}` payload.
#[derive(Clone, Debug, PartialEq, Eq, DeriveSerialize, Deserialize)]
pub struct NetworkInterface {
    pub iface_id: String,
    pub host_dev_name: String,
    pub guest_mac: String,
}

/// `PUT /machine-config` payload.
#[derive(Clone, Debug, PartialEq, Eq, DeriveSerialize, Deserialize)]
pub struct MachineConfig {
    pub vcpu_count: u8,
    pub mem_size_mib: u16,
    pub smt: bool,
}

/// `PUT /actions` payload.
#[derive(Clone, Debug, PartialEq, Eq, DeriveSerialize, Deserialize)]
pub struct Action {
    pub action_type: String,
}

/// `GET /` response from a Firecracker instance.
#[derive(Clone, Debug, PartialEq, Eq, DeriveSerialize, Deserialize)]
pub struct InstanceInfo {
    pub id: String,
    pub state: String,
    pub vmm_version: String,
}

/// Client for a single Firecracker instance's API UNIX domain socket.
#[derive(Clone, Debug)]
pub struct FirecrackerApi {
    socket_path: PathBuf,
}

impl FirecrackerApi {
    /// Create a client targeting the Firecracker API socket at `socket_path`.
    #[must_use]
    pub fn new(socket_path: impl Into<PathBuf>) -> Self {
        Self {
            socket_path: socket_path.into(),
        }
    }

    /// The API socket path.
    #[must_use]
    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    /// Configure the kernel image and command line (`PUT /boot-source`).
    ///
    /// # Errors
    ///
    /// Fails when the socket cannot be reached or Firecracker rejects the configuration.
    #[instrument(level = "debug", skip(self, boot_source), fields(socket = %self.socket_path.display()))]
    pub async fn put_boot_source(&self, boot_source: &BootSource) -> Result<()> {
        self.put_json("/boot-source", boot_source).await
    }

    /// Attach a virtio-blk drive (`PUT /drives/{drive_id}`).
    ///
    /// # Errors
    ///
    /// Fails when the socket cannot be reached or Firecracker rejects the drive.
    #[instrument(level = "debug", skip(self, drive), fields(socket = %self.socket_path.display(), drive_id = %drive.drive_id))]
    pub async fn put_drive(&self, drive: &Drive) -> Result<()> {
        let path = format!("/drives/{}", drive.drive_id);
        self.put_json(&path, drive).await
    }

    /// Attach a virtio-net interface (`PUT /network-interfaces/{iface_id}`).
    ///
    /// # Errors
    ///
    /// Fails when the socket cannot be reached or Firecracker rejects the interface.
    #[instrument(level = "debug", skip(self, interface), fields(socket = %self.socket_path.display(), iface_id = %interface.iface_id))]
    pub async fn put_network_interface(&self, interface: &NetworkInterface) -> Result<()> {
        let path = format!("/network-interfaces/{}", interface.iface_id);
        self.put_json(&path, interface).await
    }

    /// Configure vCPU count and memory (`PUT /machine-config`).
    ///
    /// # Errors
    ///
    /// Fails when the socket cannot be reached or Firecracker rejects the machine config.
    #[instrument(level = "debug", skip(self, config), fields(socket = %self.socket_path.display()))]
    pub async fn put_machine_config(&self, config: &MachineConfig) -> Result<()> {
        self.put_json("/machine-config", config).await
    }

    /// Trigger a Firecracker lifecycle action (`InstanceStart` or `SendCtrlAltDel`).
    ///
    /// # Errors
    ///
    /// Fails when the socket cannot be reached or Firecracker rejects the action.
    #[instrument(level = "debug", skip(self), fields(socket = %self.socket_path.display(), action_type))]
    pub async fn put_action(&self, action_type: &str) -> Result<()> {
        let payload = Action {
            action_type: action_type.to_owned(),
        };
        self.put_json("/actions", &payload).await
    }

    /// Read instance status (`GET /`).
    ///
    /// # Errors
    ///
    /// Fails when the socket cannot be reached or the response cannot be parsed.
    #[instrument(level = "debug", skip(self), fields(socket = %self.socket_path.display()))]
    pub async fn get_instance_info(&self) -> Result<InstanceInfo> {
        self.get_json("/").await
    }

    async fn put_json<T: Serialize>(&self, path: &str, payload: &T) -> Result<()> {
        let body =
            serde_json::to_vec(payload).context("Failed to serialize Firecracker payload")?;
        let (status, response_body) = self.request("PUT", path, Some(&body)).await?;
        if (200..300).contains(&status) {
            return Ok(());
        }
        bail!(FirecrackerError::ApiError {
            method: "PUT",
            path: path.to_owned(),
            status,
            body: response_body,
        })
    }

    async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let (status, response_body) = self.request("GET", path, None).await?;
        if !(200..300).contains(&status) {
            bail!(FirecrackerError::ApiError {
                method: "GET",
                path: path.to_owned(),
                status,
                body: response_body,
            });
        }
        serde_json::from_str(&response_body)
            .with_context(|| format!("Failed to parse Firecracker response for GET {path}"))
    }

    async fn request(
        &self,
        method: &'static str,
        path: &str,
        body: Option<&[u8]>,
    ) -> Result<(u16, String)> {
        let mut stream = UnixStream::connect(&self.socket_path)
            .await
            .with_context(|| {
                format!(
                    "Failed to connect to Firecracker API socket {}",
                    self.socket_path.display()
                )
            })?;
        let content_len = body.map_or(0, <[u8]>::len);
        let mut request = format!(
            "{method} {path} HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nConnection: close\r\n"
        );
        if body.is_some() {
            let _ = write!(
                request,
                "Content-Type: application/json\r\nContent-Length: {content_len}\r\n"
            );
        }
        request.push_str("\r\n");
        stream
            .write_all(request.as_bytes())
            .await
            .context("Failed to write Firecracker API request headers")?;
        if let Some(body) = body {
            stream
                .write_all(body)
                .await
                .context("Failed to write Firecracker API request body")?;
        }
        stream
            .flush()
            .await
            .context("Failed to flush Firecracker API request")?;

        let mut reader = BufReader::new(stream);
        let mut status_line = String::new();
        reader
            .read_line(&mut status_line)
            .await
            .context("Failed to read Firecracker API response status")?;
        let status = parse_status_code(&status_line)?;

        let mut content_length: Option<usize> = None;
        loop {
            let mut line = String::new();
            let read = reader
                .read_line(&mut line)
                .await
                .context("Failed to read Firecracker API response header")?;
            if read == 0 || line == "\r\n" || line == "\n" {
                break;
            }
            if let Some((name, value)) = line.split_once(':')
                && name.trim().eq_ignore_ascii_case("content-length")
            {
                content_length = Some(
                    value
                        .trim()
                        .parse::<usize>()
                        .context("Invalid Content-Length from Firecracker API")?,
                );
            }
        }

        let response_bytes = match content_length {
            Some(len) if len > MAX_RESPONSE_BODY_BYTES => {
                bail!("Firecracker API response exceeds {MAX_RESPONSE_BODY_BYTES} bytes");
            }
            Some(len) => {
                let mut buf = vec![0u8; len];
                reader
                    .read_exact(&mut buf)
                    .await
                    .context("Failed to read Firecracker API response body")?;
                buf
            }
            None if status == 204 || status == 304 || status < 200 => Vec::new(),
            None => {
                let mut buf = Vec::new();
                reader
                    .take(MAX_RESPONSE_BODY_BYTES as u64)
                    .read_to_end(&mut buf)
                    .await
                    .context("Failed to read Firecracker API response body")?;
                buf
            }
        };

        Ok((
            status,
            String::from_utf8_lossy(&response_bytes).into_owned(),
        ))
    }
}

fn parse_status_code(status_line: &str) -> Result<u16> {
    let mut parts = status_line.split_whitespace();
    let _version = parts
        .next()
        .context("Empty status line from Firecracker API")?;
    let code = parts
        .next()
        .context("Missing status code from Firecracker API")?;
    code.parse::<u16>()
        .with_context(|| format!("Invalid HTTP status code from Firecracker API: {code}"))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use tempfile::tempdir;
    use tokio::net::UnixListener;
    use tokio::time::timeout;

    use super::*;

    async fn read_request_line(stream: &mut UnixStream) -> String {
        let mut reader = BufReader::new(stream);
        let mut request_line = String::new();
        reader.read_line(&mut request_line).await.unwrap();
        let mut len = 0usize;
        loop {
            let mut header = String::new();
            reader.read_line(&mut header).await.unwrap();
            if header == "\r\n" || header.is_empty() {
                break;
            }
            if let Some((k, v)) = header.split_once(':')
                && k.trim().eq_ignore_ascii_case("content-length")
            {
                len = v.trim().parse().unwrap();
            }
        }
        let mut body = vec![0u8; len];
        if len > 0 {
            reader.read_exact(&mut body).await.unwrap();
        }
        request_line.trim().to_owned()
    }

    #[tokio::test]
    async fn micro_vm_002_configures_and_queries_firecracker_over_unix_socket() {
        let dir = tempdir().unwrap();
        let socket_path = dir.path().join("firecracker.sock");
        let listener = UnixListener::bind(&socket_path).unwrap();
        let recorded = Arc::new(Mutex::new(Vec::<String>::new()));
        let recorded_clone = Arc::clone(&recorded);

        let server = tokio::spawn(async move {
            for _ in 0..6 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let request_line = read_request_line(&mut stream).await;
                recorded_clone.lock().unwrap().push(request_line.clone());

                let reply = if request_line.starts_with("GET / ") {
                    let json = r#"{"id":"vm1","state":"Running","vmm_version":"1.19.0"}"#;
                    format!(
                        "HTTP/1.1 200 \r\nServer: Firecracker API\r\nConnection: keep-alive\r\nContent-Length: {}\r\n\r\n{json}",
                        json.len()
                    )
                } else {
                    "HTTP/1.1 204 \r\nServer: Firecracker API\r\nConnection: keep-alive\r\n\r\n"
                        .to_owned()
                };
                stream.write_all(reply.as_bytes()).await.unwrap();
                stream.flush().await.unwrap();
                let mut drain = [0u8; 1];
                let _ = stream.read(&mut drain).await;
            }
        });

        let api = FirecrackerApi::new(&socket_path);
        timeout(Duration::from_secs(2), async {
            api.put_machine_config(&MachineConfig {
                vcpu_count: 2,
                mem_size_mib: 512,
                smt: false,
            })
            .await
            .unwrap();
            api.put_boot_source(&BootSource {
                kernel_image_path: "/vmlinux".to_owned(),
                boot_args: "console=ttyS0 reboot=k panic=1".to_owned(),
            })
            .await
            .unwrap();
            api.put_drive(&Drive {
                drive_id: "rootfs".to_owned(),
                path_on_host: "/rootfs.ext4".to_owned(),
                is_root_device: true,
                is_read_only: false,
            })
            .await
            .unwrap();
            api.put_network_interface(&NetworkInterface {
                iface_id: "eth0".to_owned(),
                host_dev_name: "mvm1-abcd1234".to_owned(),
                guest_mac: "52:54:00:aa:bb:cc".to_owned(),
            })
            .await
            .unwrap();
            api.put_action("InstanceStart").await.unwrap();
            let info = api.get_instance_info().await.unwrap();
            assert_eq!(info.id, "vm1");
            assert_eq!(info.state, "Running");
        })
        .await
        .unwrap();
        server.await.unwrap();

        assert_eq!(
            *recorded.lock().unwrap(),
            vec![
                "PUT /machine-config HTTP/1.1",
                "PUT /boot-source HTTP/1.1",
                "PUT /drives/rootfs HTTP/1.1",
                "PUT /network-interfaces/eth0 HTTP/1.1",
                "PUT /actions HTTP/1.1",
                "GET / HTTP/1.1",
            ]
        );
    }

    #[tokio::test]
    async fn micro_vm_014_non_2xx_firecracker_api_response_returns_api_error() {
        let dir = tempdir().unwrap();
        let socket_path = dir.path().join("firecracker.sock");
        let listener = UnixListener::bind(&socket_path).unwrap();

        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let _ = read_request_line(&mut stream).await;
            let body = r#"{"fault_message":"Invalid kernel path"}"#;
            let reply = format!(
                "HTTP/1.1 400 Bad Request\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(reply.as_bytes()).await.unwrap();
        });

        let api = FirecrackerApi::new(&socket_path);
        let err = api
            .put_boot_source(&BootSource {
                kernel_image_path: "/missing".to_owned(),
                boot_args: String::new(),
            })
            .await
            .unwrap_err();
        server.await.unwrap();

        assert!(matches!(
            err.downcast_ref::<FirecrackerError>(),
            Some(FirecrackerError::ApiError {
                method: "PUT",
                path,
                status: 400,
                body,
            }) if path == "/boot-source" && body.contains("Invalid kernel path")
        ));
    }
}
