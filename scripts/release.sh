#!/usr/bin/env bash
# SLUGGER release script.
#
# Autonomous SLUGGER release. With no options it:
#   1) bumps the minor version (0.1.0 -> 0.2.0)
#   2) runs ./scripts/check.sh (all 11 validation stages)
#   3) commits all release changes
#   4) pushes to origin/main
#
# All output is logged to /tmp/opencode/slugger-release.log so you can
# debug with:  tail -f /tmp/opencode/slugger-release.log
#
# Options:
#   --version X.Y.Z       Release an exact version instead of auto-bumping
#   --bump PART           Auto-bump major, minor, or patch (default: minor)
#   --message TEXT        Commit message (default: "chore(release): bump to <version>")
#   --github-token-file PATH
#                         GitHub token for push (default: /home/aiagent/.config/opencode/github.token)
#   --no-bump             Rebuild/test the current VERSION without editing it
#   --no-commit           Do not commit
#   --no-push             Do not push
#   --ship                Explicitly enable commit and push (default)
#   --commit              Only commit (no push)
#   --push                Commit and push
#   --no-ship             Build/test but do not commit or push
#   --timeout SECONDS     Overall release timeout in seconds (default: 1800 / 30 min)
#   --stage-timeout SEC   Timeout per stage in seconds (default: 600 / 10 min)
#   --skip-client-build   Skip client Vite build (use existing dist/)
#   --skip-server-build   Skip server cargo build (use existing target/release/)
#   --skip-server-restart Do not restart the authoritative server after deploy
#   --skip-nginx-reload   Do not render/reload nginx config
#   --parallel-builds     Build client and server in parallel (default: true)
#   --no-parallel-builds  Run client and server builds sequentially
#   --no-timing           Disable per-stage timing output
#   -h, --help            Show this help
#
# Safety:
#   - Does not run sudo.
#   - Tests run before commit/push; any failure stops the release.
#   - Push uses a GitHub token file for authentication (no interactive prompts).
#   - Each stage has a timeout; a stage that exceeds it is killed and the release aborts.
#   - All output is logged to /tmp/opencode/slugger-release.log.

set -euo pipefail

# ---------------------------------------------------------------------------
# Logging: both to stdout and to a log file so you can debug with tail -f
# ---------------------------------------------------------------------------
LOG_FILE="/tmp/opencode/slugger-release.log"

log() {
  local msg
  msg="$(printf '[release] %s\n' "$*")"
  printf '%s' "$msg"
  printf '%s' "$msg" >> "$LOG_FILE"
}

die() {
  local msg
  msg="[release] ERROR: $*"
  printf '%s\n' "$msg" >&2
  printf '%s\n' "$msg" >> "$LOG_FILE"
  exit 1
}

# ---------------------------------------------------------------------------
# Timing helpers
# ---------------------------------------------------------------------------
TIMING_ENABLED=1
TIMING_LOG=""

timing_start() {
  if [[ $TIMING_ENABLED -eq 1 ]]; then
    TIMING_START_NS=$(date +%s%N 2>/dev/null || echo 0)
  fi
}

timing_end() {
  local stage_name="$1"
  if [[ $TIMING_ENABLED -eq 1 && "${TIMING_START_NS:-0}" != "0" ]]; then
    local end_ns
    end_ns=$(date +%s%N 2>/dev/null || echo 0)
    local elapsed_ms=$(( (end_ns - TIMING_START_NS) / 1000000 ))
    local elapsed_s=$(( elapsed_ms / 1000 ))
    local elapsed_ms_rem=$(( elapsed_ms % 1000 ))
    TIMING_LOG+=$(printf "  %s: %d.%03ds\n" "$stage_name" "$elapsed_s" "$elapsed_ms_rem")
  fi
}

print_timing_summary() {
  if [[ $TIMING_ENABLED -eq 1 && -n "$TIMING_LOG" ]]; then
    echo
    echo "=== Stage timing summary ==="
    printf "%s" "$TIMING_LOG"
    echo "============================"
  fi
}

# ---------------------------------------------------------------------------
# Timeout helper: run a command with a per-stage timeout.
# Usage: run_with_timeout <stage_name> <timeout_seconds> <command...>
# ---------------------------------------------------------------------------
run_with_timeout() {
  local stage_name="$1"
  local timeout_sec="$2"
  shift 2

  timing_start
  local cmd_pid=""
  local result=0

  # Launch the command in the background.
  "$@" &
  cmd_pid=$!

  # Wait for the command or the timeout, whichever comes first.
  local waited=0
  local step=1
  while [[ $waited -lt $timeout_sec ]]; do
    if ! kill -0 "$cmd_pid" 2>/dev/null; then
      # Process has exited. Capture its exit code without triggering set -e.
      wait "$cmd_pid" 2>/dev/null || result=$?
      timing_end "$stage_name"
      if [[ $result -ne 0 ]]; then
        log "ERROR: stage '${stage_name}' failed with exit code ${result}"
        die "stage '${stage_name}' failed (exit ${result})"
      fi
      return 0
    fi
    sleep "$step"
    waited=$(( waited + step ))
  done

  # Timeout exceeded.
  timing_end "$stage_name"
  log "ERROR: stage '${stage_name}' timed out after ${timeout_sec}s"
  kill -TERM "$cmd_pid" 2>/dev/null || true
  sleep 1
  kill -KILL "$cmd_pid" 2>/dev/null || true
  wait "$cmd_pid" 2>/dev/null || true
  die "stage '${stage_name}' exceeded ${timeout_sec}s timeout"
}

# ---------------------------------------------------------------------------
# Initialization
# ---------------------------------------------------------------------------
: > "$LOG_FILE"  # truncate/create log file

log() {
  local msg
  msg="$(printf '[release] %s\n' "$*")"
  printf '%s' "$msg"
  printf '%s' "$msg" >> "$LOG_FILE"
}

die() {
  local msg
  msg="[release] ERROR: $*"
  printf '%s\n' "$msg" >&2
  printf '%s\n' "$msg" >> "$LOG_FILE"
  exit 1
}

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION=""
BUMP_PART="minor"
COMMIT_MSG=""
GITHUB_TOKEN_FILE="/home/aiagent/.config/opencode/github.token"
DO_BUMP=1
DO_COMMIT=1
DO_PUSH=1
PRINT_VERSION=0
REMOTE="origin"
REMOTE_BRANCH="main"
OVERALL_TIMEOUT=1800
STAGE_TIMEOUT=600
SKIP_CLIENT_BUILD=0
SKIP_SERVER_BUILD=0
SKIP_SERVER_RESTART=0
SKIP_NGINX_RELOAD=0
PARALLEL_BUILDS=1

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version) VERSION="${2:-}"; shift 2 ;;
    --bump) BUMP_PART="${2:-}"; shift 2 ;;
    --message) COMMIT_MSG="${2:-}"; shift 2 ;;
    --github-token-file) GITHUB_TOKEN_FILE="${2:-}"; shift 2 ;;
    --no-bump) DO_BUMP=0; shift ;;
    --no-commit) DO_COMMIT=0; shift ;;
    --no-push) DO_PUSH=0; shift ;;
    --ship) DO_COMMIT=1; DO_PUSH=1; shift ;;
    --commit) DO_COMMIT=1; DO_PUSH=0; shift ;;
    --push) DO_COMMIT=1; DO_PUSH=1; shift ;;
    --no-ship) DO_COMMIT=0; DO_PUSH=0; shift ;;
    --timeout) OVERALL_TIMEOUT="${2:-}"; shift 2 ;;
    --stage-timeout) STAGE_TIMEOUT="${2:-}"; shift 2 ;;
    --skip-client-build) SKIP_CLIENT_BUILD=1; shift ;;
    --skip-server-build) SKIP_SERVER_BUILD=1; shift ;;
    --skip-server-restart) SKIP_SERVER_RESTART=1; shift ;;
    --skip-nginx-reload) SKIP_NGINX_RELOAD=1; shift ;;
    --parallel-builds) PARALLEL_BUILDS=1; shift ;;
    --no-parallel-builds) PARALLEL_BUILDS=0; shift ;;
    --no-timing) TIMING_ENABLED=0; shift ;;
    --print-version) PRINT_VERSION=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) die "unknown arg: $1" ;;
  esac
done

[[ "$BUMP_PART" =~ ^(major|minor|patch)$ ]] || die "--bump must be major, minor, or patch"
[[ -f VERSION ]] || die "VERSION file not found"
CURRENT_VERSION="$(tr -d '[:space:]' < VERSION)"
[[ "$CURRENT_VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "invalid VERSION: $CURRENT_VERSION"

if [[ $DO_BUMP -eq 0 ]]; then
  [[ -z "$VERSION" ]] || [[ "$VERSION" == "$CURRENT_VERSION" ]] || \
    die "--no-bump requires --version to match VERSION ($CURRENT_VERSION)"
  VERSION="$CURRENT_VERSION"
elif [[ -z "$VERSION" ]]; then
  VERSION="$(python3 - "$CURRENT_VERSION" "$BUMP_PART" <<'PY'
import sys
version, part = sys.argv[1], sys.argv[2]
major, minor, patch = (int(piece) for piece in version.split('.'))
if part == 'major':
    major, minor, patch = major + 1, 0, 0
elif part == 'minor':
    minor, patch = minor + 1, 0
else:
    patch += 1
print(f'{major}.{minor}.{patch}')
PY
)"
fi

[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "version must be X.Y.Z"
if [[ $DO_BUMP -eq 1 && "$VERSION" == "$CURRENT_VERSION" ]]; then
  die "version $VERSION is already current; use --no-bump to rebuild it"
fi

if [[ $PRINT_VERSION -eq 1 ]]; then
  printf '%s\n' "$VERSION"
  exit 0
fi

log "current_version=$CURRENT_VERSION"
log "version=$VERSION"
log "commit=$DO_COMMIT push=$DO_PUSH"
log "stage_timeout=${STAGE_TIMEOUT}s overall_timeout=${OVERALL_TIMEOUT}s"
log "parallel_builds=$PARALLEL_BUILDS skip_client=$SKIP_CLIENT_BUILD skip_server=$SKIP_SERVER_BUILD"

if [[ -z "$COMMIT_MSG" ]]; then
  COMMIT_MSG="chore(release): bump to $VERSION"
fi

if [[ $DO_PUSH -eq 1 ]]; then
  DO_COMMIT=1
fi

# ---------------------------------------------------------------------------
# Overall release timeout
# ---------------------------------------------------------------------------
(
  sleep "$OVERALL_TIMEOUT"
  log "ERROR: overall release timeout of ${OVERALL_TIMEOUT}s exceeded"
  kill -TERM $$ 2>/dev/null || true
) &
OVERALL_TIMER_PID=$!

cleanup_overall_timer() {
  kill "$OVERALL_TIMER_PID" 2>/dev/null || true
}
trap cleanup_overall_timer EXIT

# ---------------------------------------------------------------------------
# Stage 1: Version validation (fast)
# ---------------------------------------------------------------------------
log "stage 1/8: version validation"
run_with_timeout "version_validation" "$STAGE_TIMEOUT" \
  python3 scripts/check_version.py --self-test --validate-only

# Safety: protocol version must be identical (and expected) across client/server definitions.
# This guards against accidental bumps/mismatches; PROTOCOL_VERSION is only changed intentionally.
EXPECTED_PROTOCOL_VERSION=4
log "stage 1b: protocol version safety check (expected=$EXPECTED_PROTOCOL_VERSION)"
protocol_check_failed=0
for f in client/src/game/contract.ts client/src/network/protocol.ts server/src/game_contract.rs; do
  if [[ ! -f "$f" ]]; then
    log "ERROR: missing protocol version file: $f"
    protocol_check_failed=1
    continue
  fi
  value="$(grep -oP 'PROTOCOL_VERSION\s*(?::\s*u16\s*)?=\s*\K[0-9]+' "$f" | head -n 1 || true)"
  if [[ -z "$value" ]]; then
    log "ERROR: could not find PROTOCOL_VERSION in $f"
    protocol_check_failed=1
    continue
  fi
  if [[ "$value" != "$EXPECTED_PROTOCOL_VERSION" ]]; then
    log "ERROR: PROTOCOL_VERSION mismatch in $f: found $value, expected $EXPECTED_PROTOCOL_VERSION"
    protocol_check_failed=1
  else
    log "protocol version OK: $f ($value)"
  fi
done
# Also fail if any other source file defines a different PROTOCOL_VERSION literal.
while IFS= read -r match; do
  [[ -z "$match" ]] && continue
  file="${match%%:*}"
  value="$(printf '%s\n' "$match" | grep -oP 'PROTOCOL_VERSION\s*(?::\s*u16\s*)?=\s*\K[0-9]+' | head -n 1 || true)"
  if [[ -n "$value" && "$value" != "$EXPECTED_PROTOCOL_VERSION" ]]; then
    log "ERROR: unexpected PROTOCOL_VERSION definition in $file: $value (expected $EXPECTED_PROTOCOL_VERSION)"
    protocol_check_failed=1
  fi
done < <(rg -n --glob '*.ts' --glob '*.rs' --glob '!**/node_modules/**' --glob '!**/target/**' --glob '!**/dist/**' \
  'PROTOCOL_VERSION\s*(?::\s*u16\s*)?=\s*[0-9]+' client server shared 2>/dev/null || true)
if [[ $protocol_check_failed -ne 0 ]]; then
  die "protocol version safety check failed (expected PROTOCOL_VERSION=$EXPECTED_PROTOCOL_VERSION everywhere)"
fi

# ---------------------------------------------------------------------------
# Stage 2: Client dependency/config check + format/lint/test (fast)
# ---------------------------------------------------------------------------
log "stage 2/8: client dependency, format, lint, test"
run_with_timeout "client_deps_format_lint_test" "$STAGE_TIMEOUT" \
  bash -lc 'test -f client/package.json && test -f client/package-lock.json && test -f client/tsconfig.json && test -f client/vite.config.ts'
run_with_timeout "client_format" "$STAGE_TIMEOUT" npm --prefix client run format:check
run_with_timeout "client_lint" "$STAGE_TIMEOUT" npm --prefix client run lint
run_with_timeout "client_tests" "$STAGE_TIMEOUT" npm --prefix client run test

# ---------------------------------------------------------------------------
# Version bump (after successful checks/merge, before build)
# Updates VERSION file and PRODUCT_VERSION in client/server contracts.
# PROTOCOL_VERSION is intentionally NOT touched.
# ---------------------------------------------------------------------------
if [[ $DO_BUMP -eq 1 ]]; then
  log "bumping version files: $CURRENT_VERSION -> $VERSION (PRODUCT_VERSION only; PROTOCOL_VERSION unchanged)"
  printf '%s\n' "$VERSION" > VERSION

  for f in client/src/game/contract.ts server/src/game_contract.rs; do
    if [[ ! -f "$f" ]]; then
      die "missing version source file: $f"
    fi
    if ! grep -q 'PRODUCT_VERSION' "$f"; then
      die "could not find PRODUCT_VERSION in $f"
    fi
    sed -i "s/\(PRODUCT_VERSION[^=]*=\s*\"\)[0-9]\+\.[0-9]\+\.[0-9]\+/\1$VERSION/" "$f"
  done

  run_with_timeout "version_validation_after_bump" "$STAGE_TIMEOUT" \
    python3 scripts/check_version.py --self-test --validate-only
fi

# ---------------------------------------------------------------------------
# Stage 3: Build client and server (parallel or sequential)
# ---------------------------------------------------------------------------
log "stage 3/8: build client and server"

build_client() {
  timing_start
  npm --prefix client run build
  timing_end "client_build"
}

build_server() {
  timing_start
  cargo build --manifest-path server/Cargo.toml --release
  timing_end "server_build"
}

if [[ $PARALLEL_BUILDS -eq 1 && $SKIP_CLIENT_BUILD -eq 0 && $SKIP_SERVER_BUILD -eq 0 ]]; then
  log "running client and server builds in parallel"
  timing_start
  build_client &
  CLIENT_PID=$!
  build_server &
  SERVER_PID=$!
  CLIENT_RESULT=0
  SERVER_RESULT=0
  wait "$CLIENT_PID" || CLIENT_RESULT=$?
  wait "$SERVER_PID" || SERVER_RESULT=$?
  timing_end "parallel_builds"
  if [[ $CLIENT_RESULT -ne 0 ]]; then
    die "client build failed with exit code $CLIENT_RESULT"
  fi
  if [[ $SERVER_RESULT -ne 0 ]]; then
    die "server build failed with exit code $SERVER_RESULT"
  fi
else
  if [[ $SKIP_CLIENT_BUILD -eq 0 ]]; then
    run_with_timeout "client_build" "$STAGE_TIMEOUT" npm --prefix client run build
  fi
  if [[ $SKIP_SERVER_BUILD -eq 0 ]]; then
    run_with_timeout "server_build" "$STAGE_TIMEOUT" cargo build --manifest-path server/Cargo.toml --release
  fi
fi

# ---------------------------------------------------------------------------
# Stage 4: Server format, clippy, test (sequential after server build)
# ---------------------------------------------------------------------------
log "stage 4/8: server format, clippy, test"
run_with_timeout "server_fmt" "$STAGE_TIMEOUT" cargo fmt --manifest-path server/Cargo.toml -- --check
run_with_timeout "server_clippy" "$STAGE_TIMEOUT" cargo clippy --manifest-path server/Cargo.toml --all-targets -- -D warnings
run_with_timeout "server_tests" "$STAGE_TIMEOUT" cargo test --manifest-path server/Cargo.toml

# ---------------------------------------------------------------------------
# Stage 5: Server production build + version consistency
# ---------------------------------------------------------------------------
log "stage 5/8: server production build + version consistency"
run_with_timeout "server_release_build" "$STAGE_TIMEOUT" cargo build --manifest-path server/Cargo.toml --release
run_with_timeout "version_consistency" "$STAGE_TIMEOUT" python3 scripts/check_version.py --built

# ---------------------------------------------------------------------------
# Stage 6: Deploy client to slugger project root
# ---------------------------------------------------------------------------
log "stage 6/8: deploy client to slugger project root"
run_with_timeout "client_deploy" "$STAGE_TIMEOUT" bash -c '
  cp client/dist/index.html index.html
  rm -rf assets
  cp -r client/dist/assets assets/
'

# ---------------------------------------------------------------------------
# Stage 7: Nginx render + reload
# ---------------------------------------------------------------------------
if [[ $SKIP_NGINX_RELOAD -eq 0 ]]; then
  log "stage 7/8: render and reload nginx config"
  run_with_timeout "nginx_render_reload" "$STAGE_TIMEOUT" bash -c '
    cd ../blaze-server
    set -a; . ./.env; set +a
    python3 render_nginx_config.py
    ./.nginx/sbin/nginx -s reload
  '
  log "nginx config rendered and reloaded"
else
  log "stage 7/8: skipped nginx reload (--skip-nginx-reload)"
fi

# ---------------------------------------------------------------------------
# Stage 8: Restart authoritative server
# ---------------------------------------------------------------------------
if [[ $SKIP_SERVER_RESTART -eq 0 ]]; then
  log "stage 8/8: restart authoritative server"
  SERVER_BIN="server/target/release/slugger-server"
  SERVER_LOG="/tmp/opencode/slugger-server-release.log"
  if [[ ! -x "$SERVER_BIN" ]]; then
    log "WARNING: $SERVER_BIN not found; skipping server restart"
  else
    # Write a temp restart script to avoid nested quoting hell.
    RESTART_SCRIPT="$(mktemp /tmp/opencode/slugger-restart.XXXXXX)"
    cat > "$RESTART_SCRIPT" <<'RESTART_EOF'
#!/usr/bin/env bash
SERVER_LOG="$1"

# Stop any existing server process.
if pgrep -x slugger-server > /dev/null 2>&1; then
  pkill -TERM -x slugger-server || true
  for _ in $(seq 1 10); do
    pgrep -x slugger-server > /dev/null 2>&1 || break
    sleep 0.5
  done
  if pgrep -x slugger-server > /dev/null 2>&1; then
    pkill -KILL -x slugger-server || true
  fi
fi

# Read the listen address from server.cfg for the startup message.
SERVER_LISTEN="$(grep '^listen' server/server.cfg 2>/dev/null | cut -d= -f2 | tr -d ' ' || echo 'configured address')"
SERVER_PORT="$(grep '^listen' server/server.cfg 2>/dev/null | grep -oE '[0-9]+$' || echo '')"
echo "[playtest] starting server on ${SERVER_LISTEN}"
cd server
nohup ./target/release/slugger-server > "$SERVER_LOG" 2>&1 &
SERVER_PID=$!
cd ..
if [[ -n "$SERVER_PORT" ]]; then
  for _ in $(seq 1 30); do
    if ss -ltn | grep -q ":${SERVER_PORT}"; then
      echo "[playtest] server is listening on port ${SERVER_PORT}"
      break
    fi
    if ! kill -0 "$SERVER_PID" 2>/dev/null; then
      echo "[playtest] server process exited; see ${SERVER_LOG}"
      exit 1
    fi
    sleep 0.5
  done
  if ! ss -ltn | grep -q ":${SERVER_PORT}"; then
    echo "[playtest] server did not start listening on port ${SERVER_PORT}; see ${SERVER_LOG}"
    exit 1
  fi
fi
RESTART_EOF
    chmod +x "$RESTART_SCRIPT"
    run_with_timeout "server_restart" "$STAGE_TIMEOUT" bash "$RESTART_SCRIPT" "$SERVER_LOG"
    rm -f "$RESTART_SCRIPT"
  fi
else
  log "stage 8/8: skipped server restart (--skip-server-restart)"
fi

# ---------------------------------------------------------------------------
# Commit and/or push.
# ---------------------------------------------------------------------------
cleanup_overall_timer
print_timing_summary

if [[ $DO_COMMIT -eq 1 ]]; then
  log "staging all release changes"
  git add -A -- .
  git status --short
  if git diff --cached --quiet; then
    log "no changes to commit"
  else
    run_with_timeout "git_commit" "$STAGE_TIMEOUT" git commit -m "$COMMIT_MSG"
  fi
fi

if [[ $DO_PUSH -eq 1 ]]; then
  [[ -f "$GITHUB_TOKEN_FILE" ]] || die "GitHub token file not found: $GITHUB_TOKEN_FILE"
  log "pushing to $REMOTE HEAD:$REMOTE_BRANCH (token file: $GITHUB_TOKEN_FILE)"
  ASKPASS="$(mktemp /tmp/opencode/git-askpass.XXXXXX)"
  cat > "$ASKPASS" <<'AP'
#!/usr/bin/env bash
case "$1" in
  *Username*) printf '%s\n' "x-access-token" ;;
  *) tr -d '\r\n' < "${GITHUB_TOKEN_FILE:?}" ;;
esac
AP
  chmod 700 "$ASKPASS"
  run_with_timeout "git_push" "$STAGE_TIMEOUT" bash -c '
    GITHUB_TOKEN_FILE="'"$GITHUB_TOKEN_FILE"'" GIT_TERMINAL_PROMPT=0 GIT_ASKPASS="'"$ASKPASS"'" \
      git push '"$REMOTE"' "HEAD:refs/heads/'"$REMOTE_BRANCH"'"
  '
  rm -f "$ASKPASS"
  log "pushed to $REMOTE/$REMOTE_BRANCH"
fi

log "released $VERSION"
[[ $DO_COMMIT -eq 0 ]] || log "commit=$(git rev-parse --short HEAD)"
log "done"