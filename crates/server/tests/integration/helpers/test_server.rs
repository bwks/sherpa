use anyhow::Result;
use axum::routing::get;
use bollard::Docker;
use dashmap::DashMap;
use db::SecretKey;
use firecracker::FirecrackerClient;
use libvirt::Qemu;
use shared::data::{
    Config, FirecrackerSettings, HostMemorySettings, OtelConfig, ScannerConfig, ServerConnection,
    TailscaleGatewaySettings, TlsConfig, VmProviders,
};
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use sherpad::api::build_router;
use sherpad::api::websocket;
use sherpad::daemon::console_sessions::ConsoleSessions;
use sherpad::daemon::link_states::LinkStates;
use sherpad::daemon::metrics::Metrics;
use sherpad::daemon::run_scanner;
use sherpad::daemon::sandbox_disks::SandboxDiskLocks;
use sherpad::daemon::state::AppState;
use sherpad::daemon::unreadable_ends::UnreadableEnds;
use sherpad::daemon::vault_seals::VaultSeals;

/// Default admin password used for test servers
pub const TEST_ADMIN_PASSWORD: &str = "TestPass123!";
/// Personal admin account used by tests that start labs; the built-in `admin` cannot.
pub const TEST_LAB_ADMIN: &str = "labadmin";
/// SSH public key registered for test users who start labs.
pub const TEST_SSH_PUBLIC_KEY: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJbRB5JhR5JhR5JhR5JhR5JhR5JhR5JhR5JhR5JhR5Jh";
/// Device password of test users who start labs: their login password on lab nodes.
pub const TEST_DEVICE_PASSWORD: &str = "Granite-Owl42!";

/// A test server that runs an in-process instance of sherpad
pub struct TestServer {
    pub addr: SocketAddr,
    pub db: db::Database,
}

impl TestServer {
    /// Start a new test server with its own in-memory database
    pub async fn start() -> Result<Self> {
        Self::start_with_config(test_config()?).await
    }

    /// Start a new test server that also runs the background scanner, every
    /// `interval_secs` seconds. Other test servers do not run it.
    pub async fn start_with_scanner(interval_secs: u64) -> Result<Self> {
        let mut config = test_config()?;
        config.scanner = ScannerConfig {
            enabled: true,
            interval_secs,
        };
        Self::start_with_config(config).await
    }

    /// Start a new test server with `config`, usually [`test_config`] with changes. The
    /// scanner runs only when `config.scanner` is enabled; [`test_config`] disables it.
    pub async fn start_with_config(config: Config) -> Result<Self> {
        let db = db::open_in_memory()
            .await?
            .with_secret_key(SecretKey::generate());
        db::apply_schema(&db).await?;
        db::verify_secret_key(&db).await?;
        db::seed_admin_user(&db, TEST_ADMIN_PASSWORD).await?;

        let docker = Docker::connect_with_local_defaults()?;
        let qemu = Qemu::default();
        let firecracker = FirecrackerClient::new(&config.firecracker.socket_path);

        let jwt_secret: Vec<u8> = (0..32).map(|_| rand::random::<u8>()).collect();

        let state = AppState {
            connections: websocket::connection::create_registry(),
            db: db.clone(),
            qemu: Arc::new(qemu),
            docker: Arc::new(docker),
            firecracker: Arc::new(firecracker),
            config: Arc::new(config),
            jwt_secret: Arc::new(jwt_secret),
            metrics: Metrics::noop(),
            pending_jobs: Arc::new(DashMap::new()),
            link_states: LinkStates::default(),
            unreadable_ends: UnreadableEnds::default(),
            vault_seals: VaultSeals::default(),
            console_sessions: ConsoleSessions::default(),
            sandbox_disk_locks: SandboxDiskLocks::default(),
        };

        if state.config.scanner.enabled {
            tokio::spawn(run_scanner(state.clone(), CancellationToken::new()));
        }

        let app = build_router()
            .route("/ws", get(websocket::handler::ws_handler))
            .with_state(state);

        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;

        tokio::spawn(async move {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .ok();
        });

        Ok(Self {
            addr,
            db: db.clone(),
        })
    }

    /// Get the WebSocket URL for this server
    pub fn ws_url(&self) -> String {
        format!("ws://{}/ws", self.addr)
    }
}

/// The server configuration test servers start with.
pub fn test_config() -> Result<Config> {
    Ok(Config {
        name: "test-server".to_string(),
        server_ipv4: Ipv4Addr::LOCALHOST,
        server_ipv6: None,
        ws_port: 0,
        http_port: 0,
        vm_provider: VmProviders::default(),
        qemu_bin: "/usr/bin/qemu-system-x86_64".to_string(),
        // Use a range that doesn't conflict with host interfaces (enp3s0 uses 172.31.0.0/16)
        management_prefix_ipv4: "10.200.0.0/16".parse()?,
        management_prefix_ipv6: None,
        images_dir: "/opt/sherpa/images".to_string(),
        containers_dir: "/opt/sherpa/containers".to_string(),
        bins_dir: "/opt/sherpa/bins".to_string(),
        allow_signup: false,
        container_images: vec![],
        server_connection: ServerConnection::default(),
        tls: TlsConfig::default(),
        otel: OtelConfig::default(),
        scanner: ScannerConfig {
            enabled: false,
            ..ScannerConfig::default()
        },
        tailscale: TailscaleGatewaySettings::default(),
        host_memory: HostMemorySettings::default(),
        firecracker: FirecrackerSettings::default(),
    })
}

/// Open a fresh, empty in-memory database with the schema applied and no users. Used by tests
/// that check startup behaviour before the admin account exists.
pub async fn empty_database() -> Result<db::Database> {
    let db = db::open_in_memory().await?;
    db::apply_schema(&db).await?;
    Ok(db)
}
