#!/usr/bin/env bash
set -euo pipefail

# SLUGGER release script.
#
# Autonomous SLUGGER release. With no options it:
#   1) bumps the minor version (0.1.0 -> 0.2.0)
#   2) runs ./scripts/check.sh (all 11 validation stages)
#   3) commits all release changes
#   4) pushes to origin/main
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
#   -h, --help            Show this help
#
# Safety:
#   - Does not run sudo.
#   - Tests run before commit/push; any failure stops the release.
#   - Push uses a GitHub token file for authentication (no interactive prompts).

usage() {
  cat <<'USAGE'
Usage: scripts/release.sh [options]

Autonomous SLUGGER release. With no options it:
  1) bumps the minor version (0.1.0 -> 0.2.0)
  2) runs ./scripts/check.sh (all 11 validation stages)
  3) commits all release changes
  4) pushes to origin/main

Options:
  --version X.Y.Z       Release an exact version instead of auto-bumping
  --bump PART           Auto-bump major, minor, or patch (default: minor)
  --message TEXT        Commit message (default: "chore(release): bump to <version>")
  --github-token-file PATH
                        GitHub token for push (default: /home/aiagent/.config/opencode/github.token)
  --no-bump             Rebuild/test the current VERSION without editing it
  --no-commit           Do not commit
  --no-push             Do not push
  --ship                Explicitly enable commit and push (default)
  --commit              Only commit (no push)
  --push                Commit and push
  --no-ship             Build/test but do not commit or push
  -h, --help            Show this help

Safety:
  - Does not run sudo.
  - Tests run before commit/push; any failure stops the release.
  - Push uses a GitHub token file for authentication (no interactive prompts).
USAGE
}

log() { printf '[release] %s\n' "$*"; }
die() { printf '[release] ERROR: %s\n' "$*" >&2; exit 1; }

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

if [[ -z "$COMMIT_MSG" ]]; then
  COMMIT_MSG="chore(release): bump to $VERSION"
fi

if [[ $DO_PUSH -eq 1 ]]; then
  DO_COMMIT=1
fi

# Bump VERSION file.
if [[ $DO_BUMP -eq 1 ]]; then
  log "bumping VERSION to $VERSION"
  printf '%s\n' "$VERSION" > VERSION
fi

# Run the full canonical validation suite (builds client + server).
log "running ./scripts/check.sh"
./scripts/check.sh

# Deploy the built client to the slugger project root so it is served at
# https://blaze.pl/slugger/. Every client/server release must update this
# path so remote users load the current game build.
log "deploying client to slugger project root"
cp client/dist/index.html index.html
rm -rf assets
cp -r client/dist/assets assets/

# Render and reload the blaze-server nginx config so /slugger/ and /assets/
# are served with the current build. Requires CAP_NET_BIND_SERVICE on the
# nginx binary for port 443 (reapply after any nginx rebuild, see AGENTS.md).
if [[ -d ../blaze-server ]]; then
  (
    cd ../blaze-server
    set -a; . ./.env; set +a
    python3 render_nginx_config.py
    ./.nginx/sbin/nginx -s reload
  )
  log "nginx config rendered and reloaded"
else
  log "WARNING: ../blaze-server not found; skipping nginx deploy"
fi

# Restart the authoritative server so config changes (e.g. listen port)
# take effect. check.sh already built the release binary.
log "restarting authoritative server"
SERVER_BIN="server/target/release/slugger-server"
SERVER_LOG="/tmp/opencode/slugger-server-release.log"
if [[ ! -x "$SERVER_BIN" ]]; then
  log "WARNING: $SERVER_BIN not found; skipping server restart"
else
  # Stop any existing server process.
  if pgrep -f "slugger-server" > /dev/null 2>&1; then
    log "stopping existing slugger-server"
    pkill -TERM -f "slugger-server" || true
    for _ in $(seq 1 10); do
      pgrep -f "slugger-server" > /dev/null 2>&1 || break
      sleep 0.5
    done
    if pgrep -f "slugger-server" > /dev/null 2>&1; then
      log "force-killing slugger-server"
      pkill -KILL -f "slugger-server" || true
    fi
  fi

  # Read the listen address from server.cfg for the startup message.
  SERVER_LISTEN="$(grep '^listen' server/server.cfg 2>/dev/null | cut -d= -f2 | tr -d ' ' || echo 'configured address')"
  log "starting slugger-server on ${SERVER_LISTEN}"
  nohup "$SERVER_BIN" > "$SERVER_LOG" 2>&1 &
  SERVER_PID=$!

  # Wait for the server to be listening on its configured port.
  SERVER_PORT="$(grep '^listen' server/server.cfg 2>/dev/null | grep -oE '[0-9]+$' || echo '')"
  if [[ -n "$SERVER_PORT" ]]; then
    for _ in $(seq 1 30); do
      if ss -ltn | grep -q ":${SERVER_PORT}"; then
        log "server is listening on port ${SERVER_PORT}"
        break
      fi
      if ! kill -0 "$SERVER_PID" 2>/dev/null; then
        die "server process exited; see ${SERVER_LOG}"
      fi
      sleep 0.5
    done
    if ! ss -ltn | grep -q ":${SERVER_PORT}"; then
      die "server did not start listening on port ${SERVER_PORT}; see ${SERVER_LOG}"
    fi
  fi
fi

# Commit and/or push.
if [[ $DO_COMMIT -eq 1 ]]; then
  log "staging all release changes"
  git add -A -- .
  git status --short
  if git diff --cached --quiet; then
    log "no changes to commit"
  else
    git commit -m "$COMMIT_MSG"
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
  GITHUB_TOKEN_FILE="$GITHUB_TOKEN_FILE" GIT_TERMINAL_PROMPT=0 GIT_ASKPASS="$ASKPASS" \
    git push "$REMOTE" "HEAD:refs/heads/$REMOTE_BRANCH"
  rm -f "$ASKPASS"
  log "pushed to $REMOTE/$REMOTE_BRANCH"
fi

log "released $VERSION"
[[ $DO_COMMIT -eq 0 ]] || log "commit=$(git rev-parse --short HEAD)"
log "done"
