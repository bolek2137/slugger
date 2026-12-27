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
    ArenaConfig, HitboxConfig, SimulationApi, SimulationConfig, DEFAULT_LISTEN_ADDR,
    DEFAULT_MAX_CATCH_UP_STEPS, DEFAULT_SNAPSHOT_RATE_HZ, DEFAULT_TICK_RATE_HZ,
};
use crate::version;
use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, mpsc};
use tokio::task::{JoinHandle, JoinSet};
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
        }
    }
}

impl ServerConfig {
    /// Reads `SLUGGER_LISTEN` and `SLUGGER_ALLOWED_ORIGINS` over defaults.
    pub fn from_env() -> Result<Self, ConfigError> {
        let mut config = Self::default();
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
        config.validate()?;
        Ok(config)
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
    let listener = TcpListener::bind(config.listen_addr).await?;
    let local_addr = listener.local_addr()?;
    info!(
        version = version::version(),
        %local_addr,
        tick_rate = config.tick_rate_hz,
        snapshot_rate = config.snapshot_rate_hz,
        "slugger-server listening"
    );
    serve_listener::<S, F>(listener, config, shutdown).await
}

/// Runs the world and accepts WebSocket sessions on an already-bound listener.
/// Tests use this to run on an ephemeral local port.
pub async fn serve_listener<S, F>(
    listener: TcpListener,
    config: ServerConfig,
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
                        sessions.spawn(session::run(
                            stream,
                            peer,
                            session_config,
                            command_tx,
                            broadcast_tx,
                            shared_tick,
                        ));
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

pub(crate) async fn accept_websocket(
    stream: TcpStream,
    config: &SessionConfig,
) -> Result<tokio_tungstenite::WebSocketStream<TcpStream>, String> {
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
        assert_eq!(config.listen_addr.to_string(), "127.0.0.1:7777");
        assert_eq!(config.tick_rate_hz, 120);
        assert_eq!(config.snapshot_rate_hz, 30);
        assert_eq!(config.max_catch_up_steps, 8);
        assert_eq!(config.ticks_per_snapshot(), 4);
        assert_eq!(config.handshake_timeout, Duration::from_secs(5));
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
