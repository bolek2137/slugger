# Tooling

This directory will contain verified, repository-specific scripts as the bootstrap task establishes the toolchain.

Planned scripts may include:
- `check.sh`: formatting, lint and type checks.
- `test.sh`: automated test suite.
- `build.sh`: client and server production builds.
- `release-check.sh`: release preflight and version/provenance checks.
- `deploy-staging.sh`: staging deployment.
- `deploy-production.sh`: production deployment (must enforce explicit authorization).
- `verify-production.sh`: production smoke checks.

Do not add placeholder scripts that print success without performing the stated checks. Every script must have documented prerequisites, meaningful exit codes and tests.
