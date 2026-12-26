//! SLUGGER server executable.
//! Wires the Tokio runtime to the authoritative WebSocket server runtime
//! with the concrete `sim::Simulation` as the gameplay backend.

use std::process::ExitCode;
use tracing::Level;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let first = args.next();
    match (first.as_deref(), args.next()) {
        (Some("--version" | "-V"), None) => {
            println!("slugger-server {}", slugger_server::version::version());
            return ExitCode::SUCCESS;
        }
        (Some("--listen"), _) => {
            eprintln!("slugger-server: --listen requires an address (use --listen=ADDR)");
            return ExitCode::from(2);
        }
        (Some(arg), _) => {
            eprintln!(
                "slugger-server: unexpected argument '{arg}' (try --version or --listen=ADDR)"
            );
            return ExitCode::from(2);
        }
        (None, _) => {}
    }

    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    let mut config = match slugger_server::network::ServerConfig::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("slugger-server: invalid configuration: {error}");
            return ExitCode::from(2);
        }
    };

    // Apply --listen=ADDR override if present in the original args.
    for arg in std::env::args().skip(1) {
        if let Some(addr) = arg.strip_prefix("--listen=") {
            match slugger_server::network::parse_listen_addr(addr) {
                Ok(listen_addr) => config.listen_addr = listen_addr,
                Err(error) => {
                    eprintln!("slugger-server: {error}");
                    return ExitCode::from(2);
                }
            }
        }
    }

    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(err) => {
            eprintln!("slugger-server: failed to start Tokio runtime: {err}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(err) = runtime.block_on(slugger_server::network::run_with_simulation::<
        slugger_server::sim::Simulation,
    >(config))
    {
        eprintln!("slugger-server: fatal runtime error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
