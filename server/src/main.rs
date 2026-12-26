//! Minimal SLUGGER server executable (bootstrap skeleton).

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
        (Some(arg), _) => {
            eprintln!("slugger-server: unexpected argument '{arg}' (try --version)");
            return ExitCode::from(2);
        }
        (None, _) => {}
    }

    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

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

    if let Err(err) = runtime.block_on(slugger_server::run()) {
        eprintln!("slugger-server: fatal runtime error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
