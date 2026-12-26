# BOOTSTRAP-001 — Integration Contracts

Lead-owned interface contract for the independent client and server agents. Both components must conform to these exact interfaces so that integration requires no rework.

## Ownership

| Owner | Paths |
| --- | --- |
| Client agent | `client/**` |
| Server agent | `server/**` |
| Lead / integrator | `VERSION`, `scripts/**`, `.github/**`, `docs/**`, `shared/**`, `README.md`, root `index.html`, `.gitignore` |

There is no root `package.json` or root Cargo workspace; each subsystem has its own manifest. The root `index.html` is the already-deployed `https://blaze.pl/slugger` landing page and must not be modified.

## Version interface

- Root `VERSION` is the sole source of truth: `MAJOR.MINOR.PATCH`, validated with `^\d+\.\d+\.\d+$` (currently `0.1.0`).
- **Client**: `client/vite.config.ts` reads `../VERSION`, validates it, and fails with a clear error if missing or invalid. It injects `define: { __SLUGGER_VERSION__: JSON.stringify(version) }`. `client/src/version.ts` exports `productVersion(): string` and `validateVersion(value: string): boolean` (no independent version constant). `client/src/main.ts` sets `window.__SLUGGER_VERSION__` to `productVersion()` and displays that exact string in `#version`.
- **Server**: `server/build.rs` reads `../VERSION`, validates it with the same regex, emits `cargo:rerun-if-changed=../VERSION`, and fails the build clearly if missing or invalid. `server/src/version.rs` derives `pub fn version() -> &'static str` from `include_str!("../../VERSION")` (no independent version constant) and exposes `pub fn validate_version(&str) -> bool`. `slugger-server --version` prints exactly `slugger-server <version>` and exits 0. Startup structured logging includes the same version.
- **Integrator check**: `python3 scripts/check_version.py --self-test --validate-only`, and after builds `python3 scripts/check_version.py --built` (verifies client build contains root VERSION and server `--version` equals `slugger-server <version>`).

## Client diagnostic interface

- `client/index.html` is the Vite dev/build harness (separate from the public root landing page), with `<canvas id="scene">`, `<span id="version">`, and a hidden error element `#error`.
- On successful WebGL 2 + `regl` initialization, `#version` shows the product version and `window.__SLUGGER_VERSION__` is set.
- On WebGL 2 initialization failure, `#error` becomes visible with a useful human-readable message and `window.__SLUGGER_WEBGL2_ERROR__` is set to a diagnostic string.

## Build outputs

- Client: `npm --prefix client run build` writes `client/dist/index.html` and `client/dist/assets/*.js`; `node_modules/` and `dist/` are gitignored.
- Server: `cargo build --manifest-path server/Cargo.toml` produces `server/target/debug/slugger-server`; `target/` is gitignored.
- Neither agent writes outside its owned directory.

## Test and validation commands

| Scope | Command |
| --- | --- |
| All local checks (after `npm --prefix client ci`) | `./scripts/check.sh` |
| Version validation | `python3 scripts/check_version.py --self-test --validate-only` |
| Client typecheck | `npm --prefix client run typecheck` |
| Client lint | `npm --prefix client run lint` |
| Client format check | `npm --prefix client run format:check` |
| Client unit tests | `npm --prefix client run test` |
| Client build | `npm --prefix client run build` |
| Server format check | `cargo fmt --manifest-path server/Cargo.toml -- --check` |
| Server lint | `cargo clippy --manifest-path server/Cargo.toml --all-targets -- -D warnings` |
| Server build | `cargo build --manifest-path server/Cargo.toml` |
| Server tests | `cargo test --manifest-path server/Cargo.toml` |
| Version parity of built artifacts | `python3 scripts/check_version.py --built` |
| Browser smoke test (local report) | `python3 scripts/verify_browser.py --report-only` |

CI (`.github/workflows/ci.yml`) runs every command in `./scripts/check.sh` on Node 22 and stable Rust with `rustfmt` + `clippy`. Browser verification is a local documented check, not a CI gate.
