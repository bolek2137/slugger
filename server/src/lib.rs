//! SLUGGER authoritative server library.
//!
//! Exposes the unified product version, the shared simulation contract, the
//! Phase 1 protocol and the generic WebSocket runtime. The binary lifecycle
//! remains a minimal bootstrap until the concrete `sim::Simulation`
//! implementation is available; see `network::run_with_simulation`.

pub mod game_contract;
pub mod network;
pub mod protocol;
pub mod sim;
pub mod version;

use std::io;
use tokio::signal;
use tracing::info;

/// Runs the minimal server lifecycle until a shutdown signal is received.
///
/// Startup and shutdown are logged as structured events carrying the unified
/// product version from root `VERSION`. No listener is started in this bootstrap.
pub async fn run() -> io::Result<()> {
    let product_version = version::version();

    info!(
        version = product_version,
        status = "starting",
        "slugger-server starting"
    );
    info!(
        version = product_version,
        status = "ready",
        transport = "none",
        "no listener configured; waiting for shutdown signal"
    );

    let received = wait_for_shutdown().await?;

    info!(
        version = product_version,
        status = "shutting_down",
        signal = received,
        "slugger-server stopped cleanly"
    );
    Ok(())
}

/// Waits for SIGINT (Ctrl-C) or SIGTERM and returns the signal name.
pub async fn wait_for_shutdown() -> io::Result<&'static str> {
    #[cfg(unix)]
    {
        let mut sigterm = signal::unix::signal(signal::unix::SignalKind::terminate())?;
        let mut sigint = signal::unix::signal(signal::unix::SignalKind::interrupt())?;
        tokio::select! {
            _ = sigint.recv() => Ok("SIGINT"),
            _ = sigterm.recv() => Ok("SIGTERM"),
        }
    }
    #[cfg(not(unix))]
    {
        signal::ctrl_c().await?;
        Ok("SIGINT")
    }
}
