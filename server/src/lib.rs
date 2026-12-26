//! SLUGGER authoritative server library (bootstrap skeleton).
//!
//! The library exposes the unified product version, documents the simulation
//! boundary in [`sim`], and owns the minimal process lifecycle. No network
//! listener or transport is implemented yet: final transport selection is an
//! explicit non-goal of BOOTSTRAP-001.

pub mod game_contract;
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
