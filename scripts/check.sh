#!/usr/bin/env bash
# Run the complete local BOOTSTRAP-001 validation suite.
set -euo pipefail

cd "$(dirname "$0")/.."

echo "==> version validation"
python3 scripts/check_version.py --self-test --validate-only

echo "==> client typecheck, lint, format, tests, build"
npm --prefix client run typecheck
npm --prefix client run lint
npm --prefix client run format:check
npm --prefix client run test
npm --prefix client run build

echo "==> server format, lint, build, tests"
cargo fmt --manifest-path server/Cargo.toml -- --check
cargo clippy --manifest-path server/Cargo.toml --all-targets -- -D warnings
cargo build --manifest-path server/Cargo.toml
cargo test --manifest-path server/Cargo.toml

echo "==> client/server version parity"
python3 scripts/check_version.py --built

echo "All local checks passed."
