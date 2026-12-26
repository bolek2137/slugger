# SLUGGER

A lean, browser-based multiplayer arena shooter built around momentum, bouncing movement, prediction and precision aiming.

**Working URL:** `https://blaze.pl/slugger`  
**Initial product version:** `0.1.0`  
**License:** GNU AGPL-3.0-or-later for original project code, unless a file explicitly states otherwise.

## Project principles

- Own the game loop, simulation, renderer, protocol and gameplay.
- Use WebGL 2 with `regl` as the initial rendering foundation.
- Keep the visual style simple, geometric and cartoon-like.
- Optimize deliberately: batch work, reuse memory, minimize state changes and measure performance.
- The server is authoritative. No client-side gameplay prediction in the MVP.
- Client-side cosmetic prediction is allowed; clients never decide damage.
- Client and server are one product and always share one release version.
- Agents work autonomously within documented boundaries.

## Start here

1. Read [`AGENTS.md`](AGENTS.md).
2. Read [`docs/PROJECT.md`](docs/PROJECT.md).
3. Read [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md).
4. Read the relevant task file and subsystem documentation before implementation.

## Repository structure

- `index.html` — public `https://blaze.pl/slugger` landing page (already deployed; preserve it).
- `VERSION` — single source of truth for the unified client/server product version.
- `client/` — TypeScript + Vite + WebGL 2 (`regl`) browser client.
- `server/` — Rust + Tokio authoritative server foundation (library + `slugger-server` binary).
- `shared/` — reserved for shared definitions and future protocol schemas.
- `scripts/` — version validation (`check_version.py`), local validation suite (`check.sh`), browser smoke test (`verify_browser.py`).
- `.github/workflows/ci.yml` — CI checks for version, client, and server.
- `docs/` — product, architecture, workflow, testing, deployment and task documentation.

## Quickstart

Prerequisites: Node.js 22, Rust with `rustfmt` and `clippy`, Python 3.12 (for validation scripts).

```bash
npm --prefix client ci
npm --prefix client run dev
cargo run --manifest-path server/Cargo.toml
```

Run all local checks:

```bash
./scripts/check.sh
```

See [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) for exact commands, version injection, and browser verification.
