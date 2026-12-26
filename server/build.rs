//! Build-time validation of the unified product version (ADR-0004).

#[path = "version_contract.rs"]
mod version_contract;

use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=../VERSION");
    println!("cargo:rerun-if-changed=version_contract.rs");
    println!("cargo:rerun-if-changed=build.rs");

    if let Err(message) =
        version_contract::read_and_validate(Path::new(version_contract::ROOT_VERSION_PATH))
    {
        eprintln!("build error: {message}");
        println!("cargo::error={message}");
        std::process::exit(1);
    }
}
