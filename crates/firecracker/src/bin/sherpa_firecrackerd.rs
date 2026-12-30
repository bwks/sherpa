#![deny(clippy::unwrap_used, clippy::expect_used)]
#![cfg_attr(not(test), forbid(unsafe_code))]

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use firecracker::daemon::{Daemon, DaemonConfig, JailerRuntime, serve};
use firecracker::jailer::{DEFAULT_UID_BASE, DEFAULT_UID_SPAN};
use shared::konst::{FIRECRACKER_DAEMON_SOCKET, SHERPA_USERNAME};
use tokio::signal;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(
    name = "sherpa-firecrackerd",
    version,
    about = "Sherpa Firecracker microVM host daemon"
)]
struct Args {
    /// UNIX socket path where sherpa-firecrackerd listens for sherpad requests.
    #[arg(long, default_value = FIRECRACKER_DAEMON_SOCKET)]
    socket: PathBuf,

    /// Group granted read/write access to the daemon UNIX socket.
    #[arg(long, default_value = SHERPA_USERNAME)]
    socket_group: String,

    /// Path to the statically linked Firecracker binary.
    #[arg(long, default_value = "/usr/local/bin/firecracker")]
    firecracker_bin: PathBuf,

    /// Path to the Firecracker jailer binary.
    #[arg(long, default_value = "/usr/local/bin/jailer")]
    jailer_bin: PathBuf,

    /// Base directory for Firecracker jailer chroots.
    #[arg(long, default_value = "/opt/sherpa/jailer")]
    chroot_base_dir: PathBuf,

    /// Directory where sherpa-firecrackerd persists microVM specs across restarts.
    #[arg(long, default_value = "/opt/sherpa/firecracker/state")]
    state_dir: PathBuf,

    /// Starting UID/GID allocated exclusively to jailed microVMs.
    #[arg(long, default_value_t = DEFAULT_UID_BASE)]
    uid_base: u32,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let args = Args::parse();
    let config = DaemonConfig {
        socket_path: args.socket,
        socket_group: (!args.socket_group.is_empty()).then_some(args.socket_group),
        firecracker_bin: args.firecracker_bin,
        jailer_bin: args.jailer_bin,
        chroot_base_dir: args.chroot_base_dir,
        state_dir: args.state_dir,
        uid_base: args.uid_base,
        uid_span: DEFAULT_UID_SPAN,
    };
    let runtime = JailerRuntime::new(&config);
    let daemon = Arc::new(Daemon::new(config, runtime)?);

    serve(daemon, async {
        let _ = signal::ctrl_c().await;
    })
    .await
}
