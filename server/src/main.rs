//! SLUGGER server executable.
//! Wires the Tokio runtime to the authoritative WebSocket server runtime
//! with the concrete `sim::Simulation` as the gameplay backend.

use std::process::ExitCode;
use tracing::Level;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut listen_addr: Option<std::net::SocketAddr> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" | "-V" => {
                println!("slugger-server {}", slugger_server::version::version());
                return ExitCode::SUCCESS;
            }
            "--listen" => {
                let Some(value) = args.next() else {
                    eprintln!(
                        "slugger-server: --listen requires an address (use --listen=ADDR or --listen ADDR)"
                    );
                    return ExitCode::from(2);
                };
                match slugger_server::network::parse_listen_addr(&value) {
                    Ok(addr) => listen_addr = Some(addr),
                    Err(error) => {
                        eprintln!("slugger-server: {error}");
                        return ExitCode::from(2);
                    }
                }
            }
            arg if arg.starts_with("--listen=") => {
                let value = &arg["--listen=".len()..];
                match slugger_server::network::parse_listen_addr(value) {
                    Ok(addr) => listen_addr = Some(addr),
                    Err(error) => {
                        eprintln!("slugger-server: {error}");
                        return ExitCode::from(2);
                    }
                }
            }
            _ => {
                eprintln!(
                    "slugger-server: unexpected argument '{arg}' (try --version or --listen=ADDR)"
                );
                return ExitCode::from(2);
            }
        }
    }

    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    let mut config = match slugger_server::network::ServerConfig::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("slugger-server: invalid configuration: {error}");
            return ExitCode::from(2);
        }
    };

    if let Some(addr) = listen_addr {
        config.listen_addr = addr;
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
