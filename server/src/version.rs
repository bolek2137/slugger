//! Unified product release version derived from the root `VERSION` file (ADR-0004).
//!
//! There is no independently maintained version constant in this crate. Both the
//! build script and this module share the same validation contract
//! (`/^[0-9]+\.[0-9]+\.[0-9]+$/`).

#[path = "../version_contract.rs"]
mod version_contract;

/// Raw contents of the root `VERSION` file, embedded at compile time.
const ROOT_VERSION: &str = include_str!("../../VERSION");

/// Returns the unified SLUGGER product version from root `VERSION`.
pub fn version() -> &'static str {
    version_contract::validate_version_text(ROOT_VERSION)
        .expect("root VERSION is validated at build time by build.rs")
}

/// Validates a semver core version string matching `/^[0-9]+\.[0-9]+\.[0-9]+$/`.
///
/// Whitespace, pre-release suffixes, build metadata, missing components and
/// non-ASCII digits are rejected.
pub fn validate_version(candidate: &str) -> bool {
    version_contract::is_semver_core(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn version_matches_root_version_file() {
        let expected = std::fs::read_to_string(Path::new("../VERSION"))
            .expect("root VERSION must exist")
            .trim()
            .to_owned();
        assert_eq!(version(), expected);
        assert!(validate_version(version()));
    }

    #[test]
    fn validate_version_accepts_semver_core() {
        for candidate in ["0.1.0", "10.20.30", "0.0.0", "1.2.345"] {
            assert!(validate_version(candidate), "expected valid: {candidate}");
        }
    }

    #[test]
    fn validate_version_rejects_invalid_strings() {
        for candidate in [
            "",
            " ",
            "0.1",
            "0.1.0.0",
            "1.2.3-alpha",
            "1.2.3+build",
            " 1.2.3",
            "1.2.3\n",
            "v1.2.3",
            "a.b.c",
            "1..3",
            "1.2.-3",
            "١.٢.٣",
        ] {
            assert!(
                !validate_version(candidate),
                "expected invalid: {candidate:?}"
            );
        }
    }

    #[test]
    fn build_time_validation_contract_checks_root_version() {
        // Same validator called by build.rs.
        let checked =
            version_contract::read_and_validate(Path::new(version_contract::ROOT_VERSION_PATH))
                .expect("root VERSION must pass build-time validation");
        assert_eq!(checked, version());

        let build_rs = include_str!("../build.rs");
        assert!(build_rs.contains("cargo:rerun-if-changed=../VERSION"));
        assert!(build_rs.contains("version_contract::read_and_validate"));
    }

    #[test]
    fn build_time_validation_reports_missing_or_invalid_version() {
        let missing = version_contract::read_and_validate(Path::new("../VERSION_DOES_NOT_EXIST"));
        assert!(missing
            .unwrap_err()
            .contains("missing or unreadable root VERSION"));

        for raw in ["", "0.1.0-rc1\n", "not-a-version\n", "1.2\n"] {
            let err = version_contract::validate_version_text(raw).unwrap_err();
            assert!(
                err.contains("invalid product version"),
                "for {raw:?}: {err}"
            );
        }
    }
}
