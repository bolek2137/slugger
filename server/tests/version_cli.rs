//! Integration check: CLI version output matches the root `VERSION` contract.

use slugger_server::version;
use std::process::Command;

#[test]
fn version_flags_print_exact_root_version() {
    let expected = format!("slugger-server {}\n", version::version());
    for flag in ["--version", "-V"] {
        let output = Command::new(env!("CARGO_BIN_EXE_slugger-server"))
            .arg(flag)
            .output()
            .expect("failed to execute slugger-server");
        assert!(
            output.status.success(),
            "{flag}: unexpected exit status {:?}",
            output.status
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "{flag}: stdout mismatch"
        );
        assert!(
            output.stderr.is_empty(),
            "{flag}: unexpected stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
