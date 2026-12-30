//! Authoritative WebSocket server runtime.
//!
//! The world/simulation is owned by one Tokio task. Session tasks communicate
//! with it through a bounded command channel and receive ordered broadcasts
//! through a bounded broadcast channel. The concrete simulation is injected by
//! the caller via [`SimulationApi`], keeping transport independent of physics.

mod origin;
mod session;
mod world;

pub mod combat;

pub use origin::is_origin_allowed;
pub use session::SessionConfig;
use world::WorldConfig;

use crate::game_contract::{
    ArenaConfig, HitboxConfig, SimulationApi, SimulationConfig, ARENA_OBSTACLES,
    DEFAULT_LISTEN_ADDR, DEFAULT_MAX_CATCH_UP_STEPS, DEFAULT_SNAPSHOT_RATE_HZ,
    DEFAULT_TICK_RATE_HZ,
};
use crate::version;
use std::future::Future;
use std::io::{self, BufReader};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::{broadcast, mpsc};
use tokio::task::{JoinHandle, JoinSet};
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;
use tracing::{info, warn};

pub const DEFAULT_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
pub const COMMAND_CHANNEL_CAPACITY: usize = 256;
pub const BROADCAST_CHANNEL_CAPACITY: usize = 32;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigError {
    pub message: String,
}

impl ConfigError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ConfigError {}

/// Runtime configuration. Defaults match `shared/protocol/PHASE1.md`.
#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub listen_addr: SocketAddr,
    pub tick_rate_hz: u32,
    pub snapshot_rate_hz: u32,
    pub max_catch_up_steps: u32,
    pub handshake_timeout: Duration,
    /// Explicit production origins (for example `https://blaze.pl`).
    /// Local development origins are always accepted; empty Origin headers
    /// are accepted for non-browser test clients.
    pub allowed_origins: Vec<String>,
    /// Path to TLS certificate chain (PEM). When set, the server uses WSS.
    pub tls_cert_path: Option<PathBuf>,
    /// Path to TLS private key (PEM). Required when `tls_cert_path` is set.
    pub tls_key_path: Option<PathBuf>,
    /// Add a stationary server-managed practice target named `BOT`.
    pub practice_bot: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            listen_addr: DEFAULT_LISTEN_ADDR
                .parse()
                .expect("contract default listen address is valid"),
            tick_rate_hz: DEFAULT_TICK_RATE_HZ,
            snapshot_rate_hz: DEFAULT_SNAPSHOT_RATE_HZ,
            max_catch_up_steps: DEFAULT_MAX_CATCH_UP_STEPS,
            handshake_timeout: DEFAULT_HANDSHAKE_TIMEOUT,
            allowed_origins: Vec::new(),
            tls_cert_path: None,
            tls_key_path: None,
            practice_bot: false,
        }
    }
}

impl ServerConfig {
    /// Reads `SLUGGER_LISTEN`, `SLUGGER_ALLOWED_ORIGINS` and
    /// `SLUGGER_PRACTICE_BOT` over defaults, and `listen`/`allowed_origins`/
    /// `tls_cert`/`tls_key`/`practice_bot` from `server.cfg` (if present) over
    /// compile-time defaults. Priority: CLI flag > env var > config file >
    /// compile-time default.
    pub fn from_env() -> Result<Self, ConfigError> {
        let mut config = Self::default();
        // Config file overrides compile-time defaults.
        if let Ok(file_config) = Self::from_file() {
            config.listen_addr = file_config.listen_addr;
            config.allowed_origins = file_config.allowed_origins;
            config.tls_cert_path = file_config.tls_cert_path;
            config.tls_key_path = file_config.tls_key_path;
            config.practice_bot = file_config.practice_bot;
        }
        // Environment variables override the config file.
        if let Some(addr) = std::env::var_os("SLUGGER_LISTEN") {
            let raw = addr.to_string_lossy();
            config.listen_addr = parse_listen_addr(&raw)?;
        }
        if let Some(origins) = std::env::var_os("SLUGGER_ALLOWED_ORIGINS") {
            config.allowed_origins = origins
                .to_string_lossy()
                .split(',')
                .map(str::trim)
                .filter(|origin| !origin.is_empty())
                .map(str::to_owned)
                .collect();
        }
        if let Some(value) = std::env::var_os("SLUGGER_PRACTICE_BOT") {
            let raw = value.to_string_lossy();
            config.practice_bot = parse_bool_setting(&raw).ok_or_else(|| {
                ConfigError::new(format!(
                    "invalid SLUGGER_PRACTICE_BOT {raw:?}: expected true/false/1/0"
                ))
            })?;
        }
        config.validate()?;
        Ok(config)
    }

    /// Finds the server configuration file.
    ///
    /// Priority:
    /// 1. `SLUGGER_CONFIG` environment variable, if set.
    /// 2. `server.cfg` in the current working directory.
    /// 3. `server/server.cfg` relative to the current working directory
    ///    (useful when the binary is launched from the project root).
    /// 4. `server.cfg` next to the executable.
    fn config_file_path() -> Option<PathBuf> {
        if let Some(path) = std::env::var_os("SLUGGER_CONFIG") {
            return Some(PathBuf::from(path));
        }
        if let Ok(cwd) = std::env::current_dir() {
            let cwd_cfg = cwd.join("server.cfg");
            if cwd_cfg.is_file() {
                return Some(cwd_cfg);
            }
            let server_cfg = cwd.join("server").join("server.cfg");
            if server_cfg.is_file() {
                return Some(server_cfg);
            }
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let exe_cfg = dir.join("server.cfg");
                if exe_cfg.is_file() {
                    return Some(exe_cfg);
                }
            }
        }
        None
    }

    /// Parses a simple `key = value` config file. Unknown keys are ignored.
    fn parse_config_file(content: &str) -> ServerConfig {
        let mut listen_addr: Option<SocketAddr> = None;
        let mut allowed_origins: Vec<String> = Vec::new();
        let mut tls_cert_path: Option<PathBuf> = None;
        let mut tls_key_path: Option<PathBuf> = None;
        let mut practice_bot: Option<bool> = None;

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = value.trim();
            match key {
                "listen" => {
                    if let Ok(addr) = value.parse::<SocketAddr>() {
                        listen_addr = Some(addr);
                    }
                }
                "allowed_origins" => {
                    allowed_origins = value
                        .split(',')
                        .map(str::trim)
                        .filter(|origin| !origin.is_empty())
                        .map(str::to_owned)
                        .collect();
                }
                "tls_cert" => {
                    tls_cert_path = Some(PathBuf::from(value));
                }
                "tls_key" => {
                    tls_key_path = Some(PathBuf::from(value));
                }
                "practice_bot" => {
                    if let Some(enabled) = parse_bool_setting(value) {
                        practice_bot = Some(enabled);
                    }
                }
                _ => {}
            }
        }

        let mut config = ServerConfig::default();
        if let Some(addr) = listen_addr {
            config.listen_addr = addr;
        }
        if !allowed_origins.is_empty() {
            config.allowed_origins = allowed_origins;
        }
        config.tls_cert_path = tls_cert_path;
        config.tls_key_path = tls_key_path;
        if let Some(enabled) = practice_bot {
            config.practice_bot = enabled;
        }
        config
    }

    /// Loads configuration from `server.cfg` if present.
    fn from_file() -> Result<ServerConfig, ConfigError> {
        let Some(path) = Self::config_file_path() else {
            return Err(ConfigError::new("no server.cfg found"));
        };
        let content = std::fs::read_to_string(&path)
            .map_err(|error| ConfigError::new(format!("failed to read {path:?}: {error}")))?;
        Ok(Self::parse_config_file(&content))
    }

    /// Creates a rustls `TlsAcceptor` from the configured certificate and key
    /// paths. Returns `None` when neither path is set (plain WS mode).
    #[allow(deprecated)]
    pub fn create_tls_acceptor(&self) -> Result<Option<TlsAcceptor>, ConfigError> {
        let Some(cert_path) = &self.tls_cert_path else {
            return Ok(None);
        };
        let Some(key_path) = &self.tls_key_path else {
            return Err(ConfigError::new(
                "tls_cert is set but tls_key is missing".to_owned(),
            ));
        };

        // Load certificate chain.
        let cert_file = std::fs::File::open(cert_path)
            .map_err(|error| ConfigError::new(format!("failed to open {cert_path:?}: {error}")))?;
        let mut cert_reader = BufReader::new(cert_file);
        let certs: Vec<rustls::pki_types::CertificateDer<'static>> =
            rustls_pemfile::certs(&mut cert_reader)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| {
                    ConfigError::new(format!("failed to parse certificates: {error}"))
                })?;

        // Load private key.
        let key_file = std::fs::File::open(key_path)
            .map_err(|error| ConfigError::new(format!("failed to open {key_path:?}: {error}")))?;
        let mut key_reader = BufReader::new(key_file);
        let keys: Vec<_> = rustls_pemfile::pkcs8_private_keys(&mut key_reader)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| ConfigError::new(format!("failed to parse private key: {error}")))?;

        if keys.is_empty() {
            return Err(ConfigError::new("no private keys found".to_owned()));
        }

        // Build rustls server config.
        let config = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(
                certs,
                rustls::pki_types::PrivateKeyDer::from(keys[0].clone_key()),
            )
            .map_err(|error| ConfigError::new(format!("failed to build TLS config: {error}")))?;

        Ok(Some(TlsAcceptor::from(Arc::new(config))))
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.tick_rate_hz == 0 {
            return Err(ConfigError::new("tick rate must be greater than zero"));
        }
        if self.snapshot_rate_hz == 0 || self.snapshot_rate_hz > self.tick_rate_hz {
            return Err(ConfigError::new(
                "snapshot rate must be greater than zero and at most the tick rate",
            ));
        }
        if !self.tick_rate_hz.is_multiple_of(self.snapshot_rate_hz) {
            return Err(ConfigError::new(
                "tick rate must be an integer multiple of snapshot rate for a consistent cadence",
            ));
        }
        if self.max_catch_up_steps == 0 {
            return Err(ConfigError::new(
                "maximum catch-up steps must be greater than zero",
            ));
        }
        if self.handshake_timeout.is_zero() {
            return Err(ConfigError::new(
                "handshake timeout must be greater than zero",
            ));
        }
        Ok(())
    }

    pub fn simulation_config(&self) -> SimulationConfig {
        SimulationConfig {
            timestep_seconds: 1.0 / self.tick_rate_hz as f32,
            arena: ArenaConfig::default(),
            movement: Default::default(),
            hitbox: HitboxConfig::default(),
            obstacles: ARENA_OBSTACLES.to_vec(),
        }
    }

    pub fn ticks_per_snapshot(&self) -> u64 {
        u64::from(self.tick_rate_hz / self.snapshot_rate_hz)
    }
}

pub fn parse_listen_addr(raw: &str) -> Result<SocketAddr, ConfigError> {
    raw.parse::<SocketAddr>().map_err(|error| {
        ConfigError::new(format!(
            "invalid listen address {raw:?}: expected HOST:PORT ({error})"
        ))
    })
}

fn parse_bool_setting(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// Parses `--listen ADDR` / `--listen=ADDR` from process arguments.
/// Returns `Ok(None)` when no override is present. `--version` handling
/// belongs to the executable.
pub fn listen_override_from_args(
    args: impl IntoIterator<Item = String>,
) -> Result<Option<SocketAddr>, ConfigError> {
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--listen" {
            let value = args
                .next()
                .ok_or_else(|| ConfigError::new("--listen requires an address"))?;
            return parse_listen_addr(&value).map(Some);
        }
        if let Some(value) = arg.strip_prefix("--listen=") {
            return parse_listen_addr(value).map(Some);
        }
    }
    Ok(None)
}

/// Runs the authoritative server until SIGINT/SIGTERM, using `S` as the
/// concrete simulation. This is the production entry point once a concrete
/// simulation is available to the binary.
pub async fn run_with_simulation<S>(config: ServerConfig) -> io::Result<()>
where
    S: SimulationApi + Send + 'static,
{
    let shutdown = async {
        match crate::wait_for_shutdown().await {
            Ok(signal) => info!(signal, "shutdown signal received"),
            Err(error) => warn!(%error, "failed to listen for shutdown signal"),
        }
    };
    serve_with_shutdown::<S, _>(config, shutdown).await
}

/// Binds the configured address and runs the server until `shutdown` resolves.
pub async fn serve_with_shutdown<S, F>(config: ServerConfig, shutdown: F) -> io::Result<()>
where
    S: SimulationApi + Send + 'static,
    F: Future<Output = ()> + Send + 'static,
{
    config
        .validate()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error.message.clone()))?;

    // Create TLS acceptor when certificate paths are configured (WSS mode).
    let tls_acceptor = config
        .create_tls_acceptor()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error.message))?;
    if tls_acceptor.is_some() {
        info!("WSS (TLS) enabled for WebSocket connections");
    }

    let listener = TcpListener::bind(config.listen_addr).await?;
    let local_addr = listener.local_addr()?;
    info!(
        version = version::version(),
        %local_addr,
        tick_rate = config.tick_rate_hz,
        snapshot_rate = config.snapshot_rate_hz,
        "slugger-server listening"
    );
    serve_listener::<S, F>(listener, config, tls_acceptor, shutdown).await
}

/// Runs the world and accepts WebSocket sessions on an already-bound listener.
/// Tests use this to run on an ephemeral local port.
pub async fn serve_listener<S, F>(
    listener: TcpListener,
    config: ServerConfig,
    tls_acceptor: Option<TlsAcceptor>,
    shutdown: F,
) -> io::Result<()>
where
    S: SimulationApi + Send + 'static,
    F: Future<Output = ()> + Send + 'static,
{
    config
        .validate()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error.message.clone()))?;

    let (command_tx, command_rx) = mpsc::channel(COMMAND_CHANNEL_CAPACITY);
    let (broadcast_tx, _) = broadcast::channel(BROADCAST_CHANNEL_CAPACITY);
    let shared_tick = Arc::new(AtomicU64::new(0));
    let world_config = WorldConfig {
        tick_rate_hz: config.tick_rate_hz,
        snapshot_rate_hz: config.snapshot_rate_hz,
        max_catch_up_steps: config.max_catch_up_steps,
        simulation: config.simulation_config(),
        practice_bot: config.practice_bot,
    };
    let world_handle: JoinHandle<()> = tokio::spawn(world::run::<S>(
        world_config,
        command_rx,
        broadcast_tx.clone(),
        Arc::clone(&shared_tick),
    ));

    tokio::pin!(shutdown);
    let mut sessions: JoinSet<()> = JoinSet::new();

    loop {
        tokio::select! {
            biased;
            _ = &mut shutdown => {
                info!("server shutdown requested");
                break;
            }
            accepted = listener.accept() => {
                match accepted {
                    Ok((stream, peer)) => {
                        let session_config = SessionConfig {
                            product_version: version::version().to_owned(),
                            tick_rate_hz: config.tick_rate_hz,
                            snapshot_rate_hz: config.snapshot_rate_hz,
                            arena: ArenaConfig::default(),
                            handshake_timeout: config.handshake_timeout,
                            allowed_origins: config.allowed_origins.clone(),
                        };
                        let command_tx = command_tx.clone();
                        let broadcast_tx = broadcast_tx.clone();
                        let shared_tick = Arc::clone(&shared_tick);
                        if let Some(tls_acceptor) = &tls_acceptor {
                            let tls_acceptor = tls_acceptor.clone();
                            sessions.spawn(async move {
                                match tls_acceptor.accept(stream).await {
                                    Ok(tls_stream) => {
                                        session::run(
                                            tls_stream,
                                            peer,
                                            session_config,
                                            command_tx,
                                            broadcast_tx,
                                            shared_tick,
                                        )
                                        .await;
                                    }
                                    Err(error) => {
                                        warn!(%peer, %error, "TLS handshake failed");
                                    }
                                }
                            });
                        } else {
                            sessions.spawn(session::run(
                                stream,
                                peer,
                                session_config,
                                command_tx,
                                broadcast_tx,
                                shared_tick,
                            ));
                        }
                    }
                    Err(error) => {
                        warn!(%error, "failed to accept connection");
                        if error.kind() == io::ErrorKind::Interrupted {
                            continue;
                        }
                        break;
                    }
                }
            }
        }
    }

    drop(command_tx);
    sessions.abort_all();
    world_handle.abort();
    Ok(())
}

fn origin_callback(
    allowed_origins: &[String],
) -> impl FnOnce(&Request, Response) -> Result<Response, ErrorResponse> + Send + 'static {
    let allowed_origins = allowed_origins.to_vec();
    move |request: &Request, response: Response| {
        let origin = match request.headers().get("Origin") {
            None => None,
            Some(value) => match value.to_str() {
                Ok(value) => Some(value),
                Err(_) => {
                    return Err(error_response(
                        StatusCode::FORBIDDEN,
                        "invalid Origin header",
                    ));
                }
            },
        };
        if is_origin_allowed(origin, &allowed_origins) {
            Ok(response)
        } else {
            warn!(origin = origin.unwrap_or(""), "rejected WebSocket origin");
            Err(error_response(
                StatusCode::FORBIDDEN,
                "origin is not allowed",
            ))
        }
    }
}

fn error_response(status: StatusCode, message: &str) -> ErrorResponse {
    let mut response = ErrorResponse::new(Some(message.to_owned()));
    *response.status_mut() = status;
    response
}

pub(crate) async fn accept_websocket<S>(
    stream: S,
    config: &SessionConfig,
) -> Result<tokio_tungstenite::WebSocketStream<S>, String>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let callback = origin_callback(&config.allowed_origins);
    let mut ws_config = tokio_tungstenite::tungstenite::protocol::WebSocketConfig::default();
    ws_config.max_message_size = Some(crate::game_contract::MAX_CLIENT_MESSAGE_BYTES);
    ws_config.max_frame_size = Some(crate::game_contract::MAX_CLIENT_MESSAGE_BYTES);
    tokio_tungstenite::accept_hdr_async_with_config(stream, callback, Some(ws_config))
        .await
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_phase1_contract() {
        let config = ServerConfig::default();
        assert_eq!(config.listen_addr.to_string(), "127.0.0.1:10003");
        assert_eq!(config.tick_rate_hz, 120);
        assert_eq!(config.snapshot_rate_hz, 30);
        assert_eq!(config.max_catch_up_steps, 8);
        assert_eq!(config.ticks_per_snapshot(), 4);
        assert_eq!(config.handshake_timeout, Duration::from_secs(5));
        assert!(!config.practice_bot);
        let simulation = config.simulation_config();
        assert_eq!(simulation.obstacles.len(), 3);
        assert_eq!(simulation.obstacles[0], ARENA_OBSTACLES[0]);
    }

    #[test]
    fn parses_config_file_listen() {
        let config = ServerConfig::parse_config_file("listen = 127.0.0.1:10003\n");
        assert_eq!(config.listen_addr.to_string(), "127.0.0.1:10003");
    }

    #[test]
    fn parses_practice_bot_config() {
        let enabled = ServerConfig::parse_config_file("practice_bot = true\n");
        assert!(enabled.practice_bot);
        let disabled = ServerConfig::parse_config_file("practice_bot = 0\n");
        assert!(!disabled.practice_bot);
        let invalid = ServerConfig::parse_config_file("practice_bot = maybe\n");
        assert!(!invalid.practice_bot);
    }

    #[test]
    fn parses_boolean_settings_case_insensitively() {
        for raw in ["1", "true", "TRUE", "yes", "on"] {
            assert_eq!(parse_bool_setting(raw), Some(true));
        }
        for raw in ["0", "false", "FALSE", "no", "off"] {
            assert_eq!(parse_bool_setting(raw), Some(false));
        }
        assert_eq!(parse_bool_setting("maybe"), None);
    }

    #[test]
    fn parses_config_file_with_comments_and_blank_lines() {
        let content = r#"
# SLUGGER server configuration
listen = 127.0.0.1:10003

allowed_origins = https://blaze.pl, https://example.com
"#;
        let config = ServerConfig::parse_config_file(content);
        assert_eq!(config.listen_addr.to_string(), "127.0.0.1:10003");
        assert_eq!(
            config.allowed_origins,
            vec![
                "https://blaze.pl".to_owned(),
                "https://example.com".to_owned()
            ]
        );
    }

    #[test]
    fn parses_config_file_ignores_unknown_keys() {
        let config = ServerConfig::parse_config_file("listen = 127.0.0.1:10003\nbogus = 1\n");
        assert_eq!(config.listen_addr.to_string(), "127.0.0.1:10003");
    }

    #[test]
    fn parses_config_file_invalid_listen_keeps_default() {
        let config = ServerConfig::parse_config_file("listen = not-an-address\n");
        assert_eq!(config.listen_addr.to_string(), "127.0.0.1:10003");
    }

    #[test]
    fn validates_rate_consistency() {
        let mut config = ServerConfig {
            snapshot_rate_hz: 0,
            ..ServerConfig::default()
        };
        assert!(config.validate().is_err());
        config.snapshot_rate_hz = 7;
        assert!(config.validate().is_err());
        config.snapshot_rate_hz = 30;
        assert!(config.validate().is_ok());
        config.tick_rate_hz = 0;
        assert!(config.validate().is_err());
        config.tick_rate_hz = 120;
        config.max_catch_up_steps = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn parses_listen_overrides() {
        assert_eq!(
            listen_override_from_args(vec!["--listen".to_owned(), "127.0.0.1:9000".to_owned()])
                .unwrap(),
            Some("127.0.0.1:9000".parse().unwrap())
        );
        assert_eq!(
            listen_override_from_args(vec!["--listen=0.0.0.0:7777".to_owned()]).unwrap(),
            Some("0.0.0.0:7777".parse().unwrap())
        );
        assert_eq!(
            listen_override_from_args(vec!["--version".to_owned()]).unwrap(),
            None
        );
        assert!(listen_override_from_args(vec!["--listen".to_owned()]).is_err());
        assert!(parse_listen_addr("not-an-address").is_err());
    }
}
