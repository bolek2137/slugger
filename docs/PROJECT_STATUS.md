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
| `/home/aiagent/slugger-combat`       | `work/combat-001-health`   | COMBAT-001 (health, damage, lifecycle, pickup) |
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

### WEAPON-001 — Railgun

- **Status:** Complete. Railgun charge timing, hitscan collision, fire validation and knockback implemented and verified. Committed on `work/weapon-001-railgun` (436e49d), awaiting integration.
- **Owner:** Rust server agent (this session).
- **Base/dependencies:** Base commit `9f9cf00`; depends on `game_contract.rs` combat types (WeaponId, FireCommand, ShotResult, DamageEvent, RAILGUN_DAMAGE=100, RAILGUN_CHARGE_MS=2000).
- **Owned files:** `server/src/sim/weapon.rs`, `server/src/sim/hitscan.rs`, `server/src/sim/railgun.rs`, `server/tests/railgun_*.rs`, `server/src/sim/README.md`.

### CLIENT-002 — Combat UI and Audio

- **Status:** Implementation complete, committed on `work/client-002-combat-ui`. Files: `client/src/combat/ui.ts`, `audio.ts`, `hud.ts`, `README.md` (+ tests); `client/src/network/combat.ts` (+ tests); `client/src/network/protocol.ts`, `socket.ts`, `index.ts` (combat message handling); `client/src/renderer/gameRenderer.ts` (railgun beam, nailgun projectiles, hit effects); `client/src/main.ts` (combat UI integration).
- **Owner:** Client subagent (CLIENT-002).
- **Base/dependencies:** Phase 2 contract commit `9f9cf00`; depends on combat types in `client/src/game/contract.ts` (Lead-owned).
- **Owned files:** `client/src/combat/**`, `client/src/network/combat.ts`.
- **Checks:** `npm --prefix client run test` (29 passed), typecheck PASS, lint PASS, format:check PASS, build PASS; `./scripts/check.sh` 11/11 PASS; `verify_browser.py` Chromium PASS (Firefox WebGL2 unavailable in headless sandbox — known limitation).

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

### COMBAT-001 — Health and Player Lifecycle

- **Status:** Implementation complete, committed on `work/combat-001-health`. Server files written: `server/src/sim/health.rs`, `damage.rs`, `lifecycle.rs`, `pickup.rs`; `server/src/sim/mod.rs` wired the new modules and processes respawn/pickups each tick; `server/src/sim/README.md` created. Test files written: `server/tests/health.rs`, `damage.rs`, `pickup.rs`.
- **Owner:** Rust server agent (COMBAT-001).
- **Base/dependencies:** Base commit `9f9cf00`; builds on `game_contract.rs` (Lead-owned: `health: i32`, `Dead` variant, `DEFAULT_HEALTH=100`, combat event types) and `sim/mod.rs`/`spawn.rs` (SIMULATION-001).
- **Owned files:** `server/src/sim/health.rs`, `damage.rs`, `lifecycle.rs`, `pickup.rs`, `server/src/sim/mod.rs`, `server/src/sim/README.md`; `server/tests/health_*.rs`, `damage_*.rs`, `pickup_*.rs`.
- **Game rules applied (Part 2 correction / ADR-0008):** spawn health exactly 100 HP; each pickup heals exactly 1 HP with no maximum cap (health accumulates 100, 101, 102, ...); pickups collectable repeatedly; respawn resets to exactly 100 HP; `i32` health; all server-authoritative.

### WEAPON-001 — Railgun

- **Status:** Implementation complete, committed on `work/weapon-001-railgun`. Implements server-authoritative railgun: per-player 2-second charge limiter, hitscan ray-vs-sphere collision with arena wall occlusion, exactly 100 damage, knockback on hit, duplicate/stale fire command rejection, and unit + integration tests.
- **Owner:** Rust server agent (WEAPON-001).
- **Base/dependencies:** Base commit `9f9cf00`; builds on `game_contract.rs` (Lead-owned: `WeaponId::Railgun`, `RAILGUN_DAMAGE=100`, `RAILGUN_CHARGE_MS=2000`) and COMBAT-001 health/damage interface.
- **Owned files:** `server/src/sim/weapon.rs`, `server/src/sim/hitscan.rs`, `server/src/sim/railgun.rs`, `server/src/sim/mod.rs` (module declarations + integration), `server/src/sim/README.md`, `server/tests/railgun.rs`.
- **Checks:** `cargo test` (47 tests pass), `cargo clippy --all-targets -D warnings` PASS, `cargo fmt --check` PASS, `cargo build --release` PASS, `./scripts/check.sh` all 11 stages PASS.

### WEAPON-002 — Nailgun

- **Status:** Complete on `work/weapon-002-nailgun` (base `9f9cf00`), committed. Implements server-authoritative nailgun: per-player 4 shots/second cadence limiter (`nailgun.rs`), physical projectile simulation with movement/lifetime/collision (`projectile.rs`), centralized tuning constants (`constants.rs`), integration into `sim::Simulation` (`fire_nailgun`, `take_damage_events`, damage application), unit + integration tests, and `server/src/sim/README.md`.
- **Owner:** Rust server agent (this task).
- **Base/dependencies:** Phase 1 contract commit `9f9cf00`; `game_contract.rs` (Lead-owned) already declares `NAILGUN_DAMAGE=5`, `NAILGUN_FIRE_INTERVAL_MS=250`, `WeaponId::Nailgun`, `DamageEvent`, `ShotResult`. Depends on COMBAT-001 for the formal health/damage interface (not yet implemented); damage is applied to authoritative player health and emitted as `DamageEvent`s at the integration point.
- **Owned files:** `server/src/sim/nailgun.rs`, `server/src/sim/projectile.rs`, `server/src/sim/constants.rs`, `server/src/sim/README.md`, `server/src/sim/mod.rs` (module declarations + integration), `server/tests/nailgun_cadence.rs`, `server/tests/projectile_sim.rs`.
- **Checks:** `cargo test` (49 tests pass), `cargo clippy --all-targets -D warnings` PASS, `cargo fmt --check` PASS, `cargo build --release` PASS, `./scripts/check.sh` all 11 stages PASS.

### NETWORK-002 — Combat Networking

- **Status:** Implementation complete, committed on `work/network-002-combat`. Server: `server/src/network/combat.rs` (CREATE), `server/src/network/mod.rs` (EXTEND), `server/src/protocol.rs` (EXTEND), `server/tests/combat_network_protocol.rs` (CREATE). Client: `client/src/network/combat.ts` (CREATE), `client/src/network/index.ts` (EXTEND), `client/src/network/socket.ts` (EXTEND), `client/src/network/protocol.ts` (EXTEND). Routes combat intentions (weaponSelect, fireCommand) from clients to the world, rejects duplicate/stale fire commands, and serializes authoritative server combat events (shotResult, damageEvent, deathEvent, respawnEvent, pickupEvent).
- **Owner:** Networking subagent.
- **Base/dependencies:** Branch base `9f9cf00`; relies on Phase 1 contract commit `792d4302763ff53f6dc42a935b90e8d5b7cb16a9`. COMBAT-001/WEAPON-001/WEAPON-002 (simulation-side hit resolution and damage application) are not yet complete, so fire commands are accepted and deduplicated but damage effects are not yet applied to the simulation; server->client combat events are defined and serializable but not yet emitted by the sim.
- **Owned files:** client network/combat + input, server network/combat + protocol/routing, server dependency manifests/notices.
- **Verification:** `cargo test`, `cargo clippy --all-targets -D warnings`, `cargo fmt --check`, `cargo build --release`, `npm --prefix client run test/typecheck/lint/format:check/build`, and `./scripts/check.sh` (all 11 stages) PASS.

## Integration status

- Shared protocol contract: `shared/protocol/PHASE1.md`.
- Browser contract: `client/src/game/contract.ts` (PROTOCOL_VERSION=2, includes combat types + sleeping respawn types).
- Server contract: `server/src/game_contract.rs` (includes health i32, Dead/Sleeping lifecycle, WakeCommand, SleepingEvent, combat constants).
- Timing: ADR-0006 120 Hz fixed simulation, 30 Hz snapshots, 60 Hz input, 100 ms interpolation, max 8 catch-up.
- Transport: WebSocket + JSON for Phase 1 (ADR-0007).
- Phase 2 ADRs: ADR-0008 (cumulative health), ADR-0009 (nailgun 5 dmg), ADR-0010 (railgun firing semantics - proposed), ADR-0011 (nailgun balance - proposed), ADR-0012 (tactical sleeping respawn), ADR-0013 (top-center scoreboard with server-assigned names).
- Completed task branches (committed to work/phase-1-integration): COMBAT-001 (513daaf), WEAPON-001 (00c2eb0), WEAPON-002 (25a2267).
- In progress: NETWORK-002, CLIENT-002.
- `./scripts/check.sh` all 11 stages PASS with Phase 2 combat contracts.
- Multiplayer evidence: MILESTONE-001 VERIFIED via `scripts/verify_multiplayer.py`.

## Known blockers / risks

- Positive Firefox WebGL2 rendering cannot be verified in the current headless sandbox; blocks final browser acceptance until a WebGL2-capable Firefox is available.
- Instanced array rendering (`vertexAttribDivisor`) not supported by SwiftShader in headless Chromium; renderer uses per-player draw calls instead (works everywhere, slightly more draw calls).
- Phase 2 subagents branched from commit 9f9cf00; they will need to rebase/merge onto the latest `work/phase-1-integration` (which now includes sleeping respawn contract types) when they complete.
- GitHub Actions execution is not recorded; local canonical validation is the current evidence.

### MOVEMENT-001 — Server Movement Redesign (complete)

- **Status:** Complete on `work/server-003-movement` (base `4e6a098`).
- **Owner:** Rust simulation agent.
- **Worktree:** `/home/aiagent/slugger-movement`.
- **Files changed:** `server/src/game_contract.rs`, `server/src/sim/motion.rs`, `server/src/sim/collision.rs`, `server/src/sim/mod.rs`, `server/src/sim/spawn.rs`, `server/src/sim/lifecycle.rs`, `server/src/network/session.rs`, `server/tests/movement_walk.rs` (new), `server/tests/movement_jump.rs` (new), `server/tests/movement_landing.rs` (new), plus test updates across `simulation_*.rs`, `damage.rs`, `health.rs`, `pickup.rs`, `projectile.rs`, `nailgun_cadence.rs`; docs: `GAME_RULES.md`, `SIMULATION.md`, `ADR-0014` (new).
- **Checks:** `cargo test` 211 passed; `cargo clippy --all-targets -D warnings` PASS; `cargo fmt --check` PASS; `cargo build --release` PASS.
- **Goal achieved:** Replaced continuous bouncing with walking + manual jumping (36 m apex = 20 × 1.8 m, 120 Hz, server-authoritative).

## Next actionable steps

1. Phase 2 subagents (COMBAT-001, WEAPON-001, WEAPON-002, NETWORK-002, CLIENT-002) are implementing on isolated worktrees branched from commit 9f9cf00.
2. When each subagent completes, review their diff, have them rebase onto latest `work/phase-1-integration` (includes sleeping respawn contracts), and run `./scripts/check.sh`.
3. Integrate completed task branches into `work/phase-1-integration`.
4. Run MILESTONE-002 multiplayer verification (two-client combat with railgun, nailgun, health pickups, sleeping respawn).
5. Benchmark 60/120/128 Hz simulation rates.
6. Verify positive Firefox WebGL2 rendering on a WebGL2-capable host.
7. Merge to `main` after review (task agents must not commit directly to main).