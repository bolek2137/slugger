# Development Guide

## Current status

BOOTSTRAP-001/002 established the initial implementation and validation framework. The client is a TypeScript/Vite WebGL 2 diagnostic scene; the server is a minimal Tokio lifecycle skeleton with no gameplay/network transport. The public `https://blaze.pl/slugger` landing page (`index.html`) remains deployed and must be preserved.

## Technology direction

- Browser client: TypeScript.
- Build/dev server: Vite.
- Graphics: WebGL 2 + `regl`.
- Shaders: GLSL ES 3.00 where appropriate.
- Server: Rust with Tokio as the initial async runtime direction.
- Audio: Web Audio API.
- Browser targets: current Chromium and Firefox.
- License: AGPL-3.0-or-later for original code.

## Prerequisites (verified)

- Node.js 22.x (`v22.23.5` verified) and npm 10.x (`10.9.9` verified)
- Rust stable toolchain (`cargo 1.100.1`, `rustc 1.100.1` verified) with `rustfmt` and `clippy`
- Python 3.12 (`python3`) for validation scripts
- Optional: Playwright Python + local Chromium/Firefox for `scripts/verify_browser.py`

## Repository structure

- `index.html` — deployed public landing page (preserve).
- `VERSION` — single source of truth for unified client/server product version (`MAJOR.MINOR.PATCH`).
- `client/` — TypeScript/Vite/regl client (`index.html` is the dev/build harness; `src/` has `renderer/`, `input/`, `simulation/`, `network/`, `version.ts`, `main.ts`).
- `server/` — Rust crate `slugger_server` + binary `slugger-server` (`src/version.rs`, `src/sim/` boundary, `tests/`).
- `shared/` — reserved for shared protocol/schema definitions.
- `scripts/` — `check.sh` (canonical validation), `check_version.py`, `verify_browser.py`.
- `.github/workflows/ci.yml` — CI running the canonical validation suite.
- `docs/` — project/architecture/testing/deployment/task docs.

## Language/process boundaries

The authoritative server is a Rust/Tokio process (`server/`). All gameplay simulation, collision, input validation and snapshot generation execute there. Browser TypeScript is served to the browser by Vite and only handles input, rendering, browser WebSocket transport and interpolation. There is no Node.js game server and no TypeScript server listener.

Vite's Node-based config/test tooling is build-time only. Client runtime code must not import Node server modules or host a server. Shared protocol definitions are contracts, not a shared gameplay implementation; see `AGENTS.md` and `docs/ARCHITECTURE.md`.

## Setup

```bash
npm --prefix client ci
```

Rust dependencies are fetched by Cargo on first build/test.

## Development commands

Client dev server:

```bash
npm --prefix client run dev
```

Client preview (after build):

```bash
npm --prefix client run build
npm --prefix client run preview
```

Server (minimal lifecycle skeleton; runs until SIGINT/SIGTERM):

```bash
cargo run --manifest-path server/Cargo.toml
```

Server version:

```bash
cargo run --manifest-path server/Cargo.toml -- --version
```

## Build, test, format, lint

Canonical full local validation (from repo root):

```bash
./scripts/check.sh
```

Targeted client commands:

```bash
npm --prefix client run typecheck
npm --prefix client run format:check
npm --prefix client run lint
npm --prefix client run test
npm --prefix client run build
```

Targeted server commands:

```bash
cargo fmt --manifest-path server/Cargo.toml -- --check
cargo clippy --manifest-path server/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path server/Cargo.toml
cargo build --manifest-path server/Cargo.toml --release
```

Version checks:

```bash
python3 scripts/check_version.py --self-test --validate-only
python3 scripts/check_version.py --built
```

Browser smoke test (local; requires Playwright browsers):

```bash
python3 scripts/verify_browser.py --report-only
```

See `docs/TESTING.md` for the full testing policy, browser verification record, and reporting requirements.

## Version injection

Root `VERSION` is the sole source of truth (ADR-0004).

- Client: `client/vite.config.ts` reads `../VERSION`, validates `MAJOR.MINOR.PATCH`, fails clearly on missing/invalid value, and injects `__SLUGGER_VERSION__`. `client/src/version.ts` exports `productVersion()`/`validateVersion()` with no independent version constant. `main.ts` sets `window.__SLUGGER_VERSION__` and renders the version in `#version`.
- Server: `server/build.rs` reads/validates `../VERSION` and emits `cargo:rerun-if-changed=../VERSION`. `server/src/version.rs` derives `version()` from `include_str!("../../VERSION")` and exposes `validate_version()`. The binary prints `slugger-server <version>` for `--version`/`-V`.
- CI/local parity check: `python3 scripts/check_version.py --built` verifies the client build contains the root version and the server binary reports the same version.

## Coding principles

- Prefer small explicit modules and interfaces.
- Avoid unnecessary frameworks, ECS, scene graphs and hidden lifecycle machinery.
- Keep simulation independent from rendering and transport.
- Centralize gameplay constants and units.
- Avoid allocations in hot loops.
- Handle errors explicitly; do not silently swallow protocol or simulation errors.
- Keep dependencies lean and justified.
- Preserve third-party licenses/notices.

## Local two-client test procedure

Not applicable yet (no networked gameplay/transport). When networking is implemented, document the exact two-client startup and verification procedure here and in `docs/TESTING.md`.
