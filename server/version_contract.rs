//! Shared product-version format contract for `build.rs` and the server library.
//!
//! Root `VERSION` is the only source of truth for the unified client/server release
//! version (ADR-0004). At build time this module validates the file; at runtime the
//! same rules back [`crate::version::validate_version`].

use std::path::Path;

/// Path to the root version file, relative to the `server/` crate root.
/// Used by `build.rs` and unit tests; the library embeds `VERSION` via `include_str!`.
#[allow(dead_code)]
pub const ROOT_VERSION_PATH: &str = "../VERSION";

/// Returns `true` iff `candidate` matches `/^[0-9]+\.[0-9]+\.[0-9]+$/`
/// (semver core only: no whitespace, pre-release or build metadata).
pub fn is_semver_core(candidate: &str) -> bool {
    let mut count = 0;
    for part in candidate.split('.') {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        count += 1;
    }
    count == 3
}

/// Validates the raw contents of a root `VERSION` file and returns the trimmed version.
pub fn validate_version_text(raw: &str) -> Result<&str, String> {
    let candidate = raw.trim();
    if !is_semver_core(candidate) {
        return Err(format!(
            "invalid product version {candidate:?}: expected MAJOR.MINOR.PATCH matching /^[0-9]+\\.[0-9]+\\.[0-9]+$/"
        ));
    }
    Ok(candidate)
}

/// Reads and validates the root `VERSION` file used by `build.rs` and unit tests.
#[allow(dead_code)]
pub fn read_and_validate(path: &Path) -> Result<String, String> {
    let raw = std::fs::read_to_string(path).map_err(|err| {
        format!(
            "missing or unreadable root VERSION at {}: {err}; \
             SLUGGER requires root VERSION containing MAJOR.MINOR.PATCH",
            path.display()
        )
    })?;
    validate_version_text(&raw).map(str::to_owned)
}
