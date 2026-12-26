# Project Status (Execution Ledger)

This is the authoritative execution ledger for SLUGGER. The Lead maintains it from actual Git state and command evidence.

**Last verified:** 2026-12-26 (Ledger updated by Lead to reflect actual Git state)

## Current phase / milestone

- **Phase:** Phase 1 — Core Engine and Multiplayer Foundations.
- **Milestone:** MILESTONE-001 — Two-Player Arena.
- **Status:** Implementation in progress on `work/phase-1-integration`; no milestone acceptance claimed.
- **Integration worktree:** `/home/aiagent/slugger-phase1`.

## Bootstrap acceptance baseline

- BOOTSTRAP-001 implementation is integrated on `work/bootstrap-001-environment` (baseline head `6de67c4`, including ARCH-001 timing decision).
- BOOTSTRAP-002 canonical validation framework is implemented and locally verified.
- ARCH-001 is complete: ADR-0006 fixes 120 Hz simulation (`1/120 s`), with independent 30 Hz snapshots, 60 Hz client input, 100 ms interpolation and max 8 catch-up steps as initial configurable targets.
- `cd /home/aiagent/slugger-bootstrap && ./scripts/check.sh` PASS on 2026-12-26: client format/lint/12 tests/build; server fmt/clippy/6 tests/release build; version parity PASS.
- `python3 scripts/verify_browser.py --report-only`: Chromium 159 PASS (WebGL2/regl non-blank render); Firefox 159 error-path PASS; positive Firefox WebGL2 rendering remains unverified because this headless environment cannot create a Firefox WebGL2 context (`FEATURE_FAILURE_WEBGL_EXHAUSTED_DRIVERS`).
- This Firefox limitation is carried as an explicit bootstrap verification gap and a MILESTONE-001 acceptance blocker. No positive Firefox result is claimed.
- Lead accepted the bootstrap as the local Phase 1 engineering baseline only on that documented, reversible basis; production/public acceptance is not implied.

## Repository / worktree state

| Path | Branch | Purpose |
| --- | --- | --- |
| `/home/aiagent/slugger` | `main` | Public landing page; no Phase 1 task commits |
| `/home/aiagent/slugger-bootstrap` | `work/bootstrap-001-environment` | Accepted bootstrap baseline source |
| `/home/aiagent/slugger-phase1` | `work/phase-1-integration` | Lead contracts and Phase 1 integration |
| `/home/aiagent/slugger-renderer` | `work/renderer-001-arena` | RENDERER-001 (created at contract base) |
| `/home/aiagent/slugger-simulation` | `work/simulation-001-movement` | SIMULATION-001 (created at contract base) |
| `/home/aiagent/slugger-network` | `work/network-001-multiplayer` | NETWORK-001 (created at contract base) |

## Phase 1 plan and dependencies

1. Lead establishes shared coordinate/timing/protocol/renderer/simulation contracts and task ownership.
2. RENDERER-001, SIMULATION-001 and NETWORK-001 proceed independently from the same integration contract commit in isolated worktrees.
3. Lead reviews and integrates each branch into `work/phase-1-integration`, running canonical checks after integration.
4. Lead connects client input, camera, interpolated snapshots and renderer; starts real server and at least two browser clients.
5. Verify MILESTONE-001 functional/technical acceptance criteria, record browser/multiplayer evidence and performance observations.
6. Merge to `main` only after required local checks and review. Positive Firefox rendering remains required for full milestone acceptance.

## Task ledger

### RENDERER-001 — Arena Rendering

- **Status:** Implementation complete, uncommitted, not yet integrated. Renderer files written: `client/src/renderer/gameRenderer.ts`, `camera.ts`, `geometry.ts`, `math.ts`, `index.ts`, `context.ts` (plus `scene.ts`, `createRenderer.ts` from bootstrap). Verified against `contract.ts` interfaces (`GameRenderer`, `CameraController`, `RenderFrame`, `SampledPlayer`).
- **Owner:** Renderer subagent (now Lead).
- **Base/dependencies:** Phase 1 contract commit `792d4302763ff53f6dc42a935b90e8d5b7cb16a9`; no runtime dependency on other task branches.
- **Owned files:** `client/src/renderer/**`.

### SIMULATION-001 — Movement Physics

- **Status:** Implementation complete, uncommitted, not yet integrated. Simulation files written: `server/src/sim/mod.rs`, `motion.rs`, `collision.rs`, `spawn.rs`; 4 test files (`simulation_movement.rs`, `simulation_collision.rs`, `simulation_input.rs`, `simulation_determinism.rs`). Implements `SimulationApi` with fixed 120 Hz stepping, golden-angle spawn, steering/gravity/integration/collision/clamp, deterministic BTreeMap ordering. All public-API tests present.
- **Owner:** Simulation subagent (now Lead).
- **Base/dependencies:** Phase 1 contract commit `792d4302763ff53f6dc42a935b90e8d5b7cb16a9`; standalone against `game_contract.rs`.
- **Owned files:** `server/src/sim/**`, `server/tests/simulation_*.rs`.

### NETWORK-001 — Multiplayer Foundation

- **Status:** Server implementation complete, uncommitted, not yet integrated. Server files written: `server/src/protocol.rs`, `server/src/network/mod.rs`, `session.rs`, `world.rs`, `origin.rs`; `server/src/lib.rs` exposes modules. Implements WebSocket JSON protocol, origin validation, sessions, world loop with bounded channels, snapshot broadcast, handshake/version negotiation. Client `MultiplayerClient` (in `client/src/network/`) not yet implemented — `client/src/main.ts` imports it but only `client/src/network/README.md` exists.
- **Owner:** Networking subagent (now Lead).
- **Base/dependencies:** Phase 1 contract commit `792d4302763ff53f6dc42a935b90e8d5b7cb16a9`; uses public simulation API without owning physics.
- **Owned files:** client network/input, server network/protocol/runtime, server dependency manifests/notices.

### NETWORK-002 — Combat Networking

- **Status:** Implementation complete, committed on `work/network-002-combat`, not yet integrated. Server: `server/src/network/combat.rs` (CREATE), `server/src/network/mod.rs` (EXTEND), `server/src/protocol.rs` (EXTEND), `server/tests/combat_network_protocol.rs` (CREATE). Client: `client/src/network/combat.ts` (CREATE), `client/src/network/index.ts` (EXTEND), `client/src/network/socket.ts` (EXTEND), `client/src/network/protocol.ts` (EXTEND). Routes combat intentions (weaponSelect, fireCommand) from clients to the world, rejects duplicate/stale fire commands, and serializes authoritative server combat events (shotResult, damageEvent, deathEvent, respawnEvent, pickupEvent).
- **Owner:** Networking subagent.
- **Base/dependencies:** Branch base `9f9cf00`; relies on Phase 1 contract commit `792d4302763ff53f6dc42a935b90e8d5b7cb16a9`. COMBAT-001/WEAPON-001/WEAPON-002 (simulation-side hit resolution and damage application) are not yet complete, so fire commands are accepted and deduplicated but damage effects are not yet applied to the simulation; server->client combat events are defined and serializable but not yet emitted by the sim.
- **Owned files:** client network/combat + input, server network/combat + protocol/routing, server dependency manifests/notices.
- **Verification:** `cargo test`, `cargo clippy --all-targets -D warnings`, `cargo fmt --check`, `cargo build --release`, `npm --prefix client run test/typecheck/lint/format:check/build`, and `./scripts/check.sh` (all 11 stages) PASS.

## Integration status

- Shared protocol contract: `shared/protocol/PHASE1.md`.
- Browser contract: `client/src/game/contract.ts`.
- Server contract: `server/src/game_contract.rs`.
- Timing: ADR-0006 120 Hz fixed simulation, 30 Hz snapshots, 60 Hz input, 100 ms interpolation, max 8 catch-up.
- Transport: WebSocket + JSON for Phase 1 (ADR-0007).
- Task integrations: ALL THREE task branches committed and merged into `work/phase-1-integration`:
  - SIMULATION-001 (d355f24), NETWORK-001 (a273ddb), RENDERER-001 (b59d85c), plus bug-fix commit (3a88902).
  - `./scripts/check.sh` all 11 stages PASS: client fmt/lint/19 tests/build, server fmt/clippy/55 tests/release build, version parity PASS.
- Multiplayer evidence: MILESTONE-001 VERIFIED via `scripts/verify_multiplayer.py`:
  - 2 players connected with unique IDs (1, 2) over WebSocket
  - Server: 120 Hz tick, 30 Hz snapshots, protocol v1, product version 0.1.0
  - Both players moved (interpolated motion 6.04m and 22.20m over 10s)
  - Remote player traced smoothly (71 samples, max 0.44m/frame step)
  - Disconnect cleanup: player count drops from 2 to 1
  - Zero console errors, 4 draw calls, ~0.3ms frame CPU
  - Full result recorded at /tmp/opencode/ (verify_multiplayer.py JSON output)

## Known blockers / risks

- Positive Firefox WebGL2 rendering cannot be verified in the current headless sandbox; blocks final browser acceptance until a WebGL2-capable Firefox is available.
- Instanced array rendering (`vertexAttribDivisor`) not supported by SwiftShader in headless Chromium; renderer uses per-player draw calls instead (works everywhere, slightly more draw calls).
- GitHub Actions execution is not recorded; local canonical validation is the current evidence.

## Next actionable steps

1. Benchmark 60/120/128 Hz simulation rates and record timing observations before treating 120 Hz baseline as final.
2. Verify positive Firefox WebGL2 rendering on a WebGL2-capable host (required for full MILESTONE-001 acceptance).
3. Merge `work/phase-1-integration` to `main` after review (task agents must not commit directly to main).
4. Phase 2 planning: railgun, nailgun, health, respawn per `docs/tasks/COMBAT-001.md`.