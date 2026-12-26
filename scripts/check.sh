#!/usr/bin/env bash
# Canonical local validation entry point for SLUGGER.
# Runs from the repository root. Fails on the first required failure and
# identifies the failing stage. Does not silently skip required checks.
set -euo pipefail

cd "$(dirname "$0")/.."

STAGE=""
on_error() {
  local exit_code=$?
  echo
  echo "CHECK FAILED at stage: ${STAGE:-unknown} (exit ${exit_code})" >&2
  exit "${exit_code}"
}
trap on_error ERR

run_stage() {
  STAGE="$1"
  shift
  echo
  echo "==> ${STAGE}"
  "$@"
}

run_stage "1/11 version validation" \
  python3 scripts/check_version.py --self-test --validate-only

run_stage "2/11 client dependency/configuration validation" \
  bash -lc 'test -f client/package.json && test -f client/package-lock.json && test -f client/tsconfig.json && test -f client/vite.config.ts'

if [ ! -d client/node_modules ]; then
  run_stage "2b/11 install client dependencies (missing node_modules)" \
    npm --prefix client ci --ignore-scripts
fi

run_stage "3/11 client formatting check" \
  npm --prefix client run format:check

run_stage "4/11 client lint" \
  npm --prefix client run lint

run_stage "5/11 client unit tests" \
  npm --prefix client run test

run_stage "6/11 client production build" \
  npm --prefix client run build

run_stage "7/11 server formatting check" \
  cargo fmt --manifest-path server/Cargo.toml -- --check

run_stage "8/11 server clippy (-D warnings)" \
  cargo clippy --manifest-path server/Cargo.toml --all-targets -- -D warnings

run_stage "9/11 server unit/integration tests" \
  cargo test --manifest-path server/Cargo.toml

run_stage "10/11 server production build" \
  cargo build --manifest-path server/Cargo.toml --release

run_stage "11/11 client/server version consistency" \
  python3 scripts/check_version.py --built

echo
echo "All required checks passed."
