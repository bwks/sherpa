//! Bidirectional serial console relay bridging a microVM's PTY master to a UNIX domain socket.

use std::fs::{self, File as StdFile, Permissions};
use std::io::ErrorKind;
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;

use anyhow::{Context, Result};
use nix::pty::{OpenptyResult, openpty};
use nix::unistd::{Group, chown};
use tokio::fs::File as TokioFile;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{Mutex, Notify, broadcast};
use tokio::task::JoinHandle;
use tracing::instrument;

const CONSOLE_SOCKET_MODE: u32 = 0o660;
const RELAY_BUF_SIZE: usize = 4096;
const BROADCAST_CAPACITY: usize = 256;

/// Running PTY-to-UNIX-socket console relay for one microVM.
pub struct ConsoleRelay {
    socket_path: PathBuf,
    shutdown: Arc<Notify>,
    tasks: Vec<JoinHandle<()>>,
}

impl ConsoleRelay {
    /// Allocate a PTY pair and bind a UNIX domain socket at `socket_path` that relays bytes
    /// bidirectionally to and from the PTY master.
    ///
    /// Returns the relay handle and the slave PTY file descriptor to attach to the microVM's
    /// stdin/stdout/stderr.
    ///
    /// # Errors
    ///
    /// Fails when the PTY cannot be allocated, the parent directory cannot be created, or the
    /// UNIX socket cannot be bound or configured.
    #[instrument(level = "debug", fields(socket = %socket_path.display(), ?socket_group))]
    pub fn spawn(socket_path: PathBuf, socket_group: Option<&str>) -> Result<(Self, OwnedFd)> {
        if let Some(parent) = socket_path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("Failed to create console directory {}", parent.display())
            })?;
        }
        remove_stale_socket(&socket_path)?;

        let OpenptyResult { master, slave } =
            openpty(None, None).context("Failed to allocate PTY for microVM console")?;
        let listener = UnixListener::bind(&socket_path)
            .with_context(|| format!("Failed to bind console socket {}", socket_path.display()))?;
        configure_socket_permissions(&socket_path, socket_group)?;

        let master_read = StdFile::from(master);
        let master_write = master_read
            .try_clone()
            .context("Failed to clone PTY master descriptor")?;
        let writer = Arc::new(Mutex::new(TokioFile::from_std(master_write)));
        let (tx, _) = broadcast::channel::<Vec<u8>>(BROADCAST_CAPACITY);
        let shutdown = Arc::new(Notify::new());

        let reader_tx = tx.clone();
        let reader_shutdown = Arc::clone(&shutdown);
        let reader_task = tokio::spawn(async move {
            let mut reader = TokioFile::from_std(master_read);
            let mut buf = [0u8; RELAY_BUF_SIZE];
            loop {
                tokio::select! {
                    () = reader_shutdown.notified() => break,
                    result = reader.read(&mut buf) => match result {
                        Ok(0) | Err(_) => break,
                        Ok(count) => {
                            let _ = reader_tx.send(buf[..count].to_vec());
                        }
                    }
                }
            }
        });

        let accept_shutdown = Arc::clone(&shutdown);
        let accept_task = tokio::spawn(async move {
            loop {
                let stream = tokio::select! {
                    () = accept_shutdown.notified() => break,
                    accepted = listener.accept() => match accepted {
                        Ok((stream, _)) => stream,
                        Err(_) => break,
                    }
                };
                let rx = tx.subscribe();
                let writer = Arc::clone(&writer);
                let client_shutdown = Arc::clone(&accept_shutdown);
                tokio::spawn(async move {
                    relay_client(stream, rx, writer, client_shutdown).await;
                });
            }
        });

        Ok((
            Self {
                socket_path,
                shutdown,
                tasks: vec![reader_task, accept_task],
            },
            slave,
        ))
    }

    /// Stop the relay and remove its UNIX socket file.
    pub fn stop(self) {
        self.shutdown.notify_waiters();
        for task in self.tasks {
            task.abort();
        }
        let _ = remove_stale_socket(&self.socket_path);
    }
}

async fn relay_client(
    stream: UnixStream,
    mut rx: broadcast::Receiver<Vec<u8>>,
    writer: Arc<Mutex<TokioFile>>,
    shutdown: Arc<Notify>,
) {
    let (mut sock_read, mut sock_write) = stream.into_split();
    let mut in_buf = [0u8; RELAY_BUF_SIZE];
    loop {
        tokio::select! {
            () = shutdown.notified() => break,
            chunk = rx.recv() => match chunk {
                Ok(bytes) => {
                    if sock_write.write_all(&bytes).await.is_err() {
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => break,
            },
            read = sock_read.read(&mut in_buf) => match read {
                Ok(0) | Err(_) => break,
                Ok(count) => {
                    let mut guard = writer.lock().await;
                    if guard.write_all(&in_buf[..count]).await.is_err() {
                        break;
                    }
                    let _ = guard.flush().await;
                }
            }
        }
    }
}

fn remove_stale_socket(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => {
            Err(error).with_context(|| format!("Failed to remove stale socket {}", path.display()))
        }
    }
}

fn configure_socket_permissions(path: &Path, socket_group: Option<&str>) -> Result<()> {
    if let Some(group_name) = socket_group
        && let Some(group) = Group::from_name(group_name)
            .with_context(|| format!("Failed to look up console group '{group_name}'"))?
    {
        let _ = chown(path, None, Some(group.gid));
    }
    fs::set_permissions(path, Permissions::from_mode(CONSOLE_SOCKET_MODE))
        .with_context(|| format!("Failed to set permissions on {}", path.display()))?;
    Ok(())
}

/// Duplicate `fd` into a `Stdio` descriptor.
///
/// # Errors
///
/// Fails when duplicating the file descriptor fails.
pub fn dup_stdio(fd: &OwnedFd) -> Result<Stdio> {
    let cloned = fd
        .as_fd()
        .try_clone_to_owned()
        .context("Failed to duplicate PTY slave descriptor")?;
    Ok(Stdio::from(cloned))
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    use tempfile::tempdir;
    use tokio::task;
    use tokio::time::{Duration, timeout};

    use super::*;

    #[tokio::test]
    async fn micro_vm_008_relays_bytes_between_pty_slave_and_unix_socket() {
        let dir = tempdir().unwrap();
        let socket_path = dir.path().join("1.serial");
        let (relay, slave) = ConsoleRelay::spawn(socket_path.clone(), None).unwrap();
        let mut slave_file = StdFile::from(slave);

        let mut client = UnixStream::connect(&socket_path).await.unwrap();
        slave_file.write_all(b"boot ok\n").unwrap();
        slave_file.flush().unwrap();

        let mut received = [0u8; 32];
        let count = timeout(Duration::from_secs(2), client.read(&mut received))
            .await
            .unwrap()
            .unwrap();
        assert!(
            String::from_utf8_lossy(&received[..count]).contains("boot ok"),
            "got {:?}",
            String::from_utf8_lossy(&received[..count])
        );

        client.write_all(b"ls\n").await.unwrap();
        client.flush().await.unwrap();
        let mut echoed = [0u8; 16];
        let read_slave = task::spawn_blocking(move || {
            let n = slave_file.read(&mut echoed).unwrap();
            echoed[..n].to_vec()
        })
        .await
        .unwrap();
        assert!(
            String::from_utf8_lossy(&read_slave).contains("ls"),
            "got {:?}",
            String::from_utf8_lossy(&read_slave)
        );

        relay.stop();
        assert!(!socket_path.exists());
    }
}
