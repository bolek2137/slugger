# Project Status (Execution Ledger)

This is the authoritative execution ledger for SLUGGER. The Lead maintains it from actual Git state and command evidence.

**Last verified:** 2026-12-27 (Ledger updated by Lead to reflect actual Git state)

## Current phase / milestone

- **Phase:** Phase 3 — Movement Redesign, Game Feel, Combat Balancing & Optimization (MILESTONE-003).
- **Milestone:** MILESTONE-001 (verified) → MILESTONE-002 (blocked: CHARACTER-001, PROJECTILE-001, AUDIO-001 incomplete due to subagent HTTP 429 rate limits) → MILESTONE-003 (in progress).
<<<<<<< HEAD
- **Status:** MOVEMENT-001 (server movement: walking + jumping) INTEGRATED into `main` at `f777315`. CAMERA-001 (client camera and controls for walking/jumping) INTEGRATED at `5d402d0`. All 11/11 check.sh stages pass, 218 server tests pass, 46 client tests pass. NETWORK-003 blocked by HTTP 429. BALANCE-001 integrated at `9a3a12c`.
- **Integration worktree:** `/home/aiagent/slugger-phase1` merged into `main` at `d8c6340`; push to origin/main blocked by GitHub authentication (no credentials in environment).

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

## Phase 2 task status (all on `main` at `4e6a098`)

| Task | Status | Commit | Branch |
|------|--------|--------|--------|
| COMBAT-001 | ✅ Integrated | 513daaf | work/combat-001-health |
| WEAPON-001 | ✅ Integrated | 00c2eb0 | work/weapon-001-railgun |
| WEAPON-002 | ✅ Integrated | 25a2267 | work/weapon-002-nailgun |
| NETWORK-002 | ✅ Integrated | ad5e20f | work/network-002-combat |
| CLIENT-002 | ✅ Integrated | 240b568 | work/client-002-combat-ui |
<<<<<<< HEAD
| CHARACTER-001 | ✅ Integrated | 383e94a | work/renderer-002-character |
| PROJECTILE-001 | 🔄 Ready for integration | 6b4f92f | work/server-002-projectile |
>>>>>>> work/renderer-002-character
| AUDIO-001 | ⏳ Waiting | — | work/client-003-audio |

### CHARACTER-001 — Humanoid Character Model with Head/Body Hitboxes

- **Status:** ✅ Implemented, compiled, unit-tested, integration-tested
- **Task spec:** `docs/tasks/CHARACTER-001.md`
- **Worktree:** `/home/aiagent/slugger-character` (branch `work/renderer-002-character`, base `63389dd`)
- **Dependencies:** RENDERER-001, SIMULATION-001 (both complete).
- **Checks:** `cargo test` 230+ pass, `cargo clippy --all-targets -D warnings` PASS, `cargo fmt --check` PASS, `cargo build --release` PASS; `npm test` 57 pass, `format:check` PASS, `lint` PASS, `build` PASS; `./scripts/check.sh` 11/11 PASS.
- **Key changes:** Server: `HitLocation` enum, `HitboxConfig` (configurable via `constants.rs`), `compute_player_hitboxes()`, head/body hitscan tracing with `hit_location`, railgun headshot hit_location, nailgun headshot (30 HP) / body (5 HP) damage differentiation, sleeping/dead players have no hitboxes. Client: `hitLocation` on `DamageEvent`, `NAILGUN_HEADSHOT_DAMAGE` constant, `HumanoidRenderer` (head/torso/arms/legs as blocks), `PlayerColor` stable per ID, sleeping players not rendered.

### PROJECTILE-001 — Server-Authoritative Projectile System with Swept Collision

- **Status:** ⚠️ Blocked by provider HTTP 429 rate limits. Task spec and worktree ready; subagent cannot run.
- **Task spec:** `docs/tasks/PROJECTILE-001.md`
- **Worktree:** `/home/aiagent/slugger-projectile` (branch `work/server-002-projectile`, base `4e6a098`)
- **Dependencies:** COMBAT-001, WEAPON-001/002, NETWORK-002 (all complete).
- **Subagent sessions attempted:** ses_d4ab5b4e3ffeh7wc2UGigXcG35 (429), ses_d4ab0f390ffeUp1J5g92XN2sMD (429)

### AUDIO-001 — Headshot Bone-Crunch Sound

- **Status:** ⏳ Waiting on CHARACTER-001 + PROJECTILE-001.
- **Task spec:** `docs/tasks/AUDIO-001.md`
- **Worktree:** `/home/aiagent/slugger-audio` (branch `work/client-003-audio`, base `4e6a098`)

## Phase 3 — In Progress

Per the Phase 3 Execution Directive, Phase 2 MILESTONE-002 acceptance cannot be claimed until CHARACTER-001, PROJECTILE-001 and AUDIO-001 are complete (blocked by provider HTTP 429 rate limits on subagents). Phase 3 proceeds independently since MOVEMENT-001 does not depend on Phase 2 character/projectile tasks.

Phase 3 task specs created:
- `docs/tasks/MOVEMENT-001.md` — Server movement redesign: walking and jumping
- `docs/tasks/CAMERA-001.md` — Client camera and controls for walking/jumping
- `docs/tasks/BALANCE-001.md` — Gameplay configuration and combat balancing
- `docs/tasks/NETWORK-003.md` — Network interfaces for movement and jump commands
- `docs/tasks/VISUAL-001.md` — Character animation and rendering
- `docs/tasks/PLAYTEST-001.md` — Playtest scenarios and measurement
- `docs/tasks/PERF-001.md` — Performance profiling

## Phase 3 task status (on `main` at `983fae6`)

| Task | Status | Commit | Branch |
|------|--------|--------|--------|
| MOVEMENT-001 | ✅ Integrated | f777315 | work/server-003-movement |
| CAMERA-001 | ✅ Integrated | 5d402d0 | work/client-004-camera |
| NETWORK-003 | ✅ Integrated | b6467db | work/network-003-movement |
| BALANCE-001 | ✅ Integrated | 9a3a12c | work/server-004-balance |
| VISUAL-001 | ✅ Integrated | fdf32bc | work/client-005-visual |
| PLAYTEST-001 | 🔄 Running (retry 1) | — | work/test-003-playtest |
| PERF-001 | ✅ Integrated | 5ce1117 | work/test-004-perf |

### MOVEMENT-001 — Server Movement Redesign: Walking and Jumping

- **Status:** ✅ Integrated into `main` at commit `f777315` (merge commit `e8833a0`).
- **Worktree:** `/home/aiagent/slugger-movement` (branch `work/server-003-movement`, base `4e6a098`)
- **Subagent session:** ses_d4aa6598cffeoPhMfwXolbhtob — COMPLETE
- **Checks:** All 11/11 `./scripts/check.sh` stages PASS; 211 server tests pass; clippy PASS; fmt PASS; release build PASS.
- **Key changes:** ARENA_HEIGHT 10→45m; PlayerState gains grounded+jump_ready; InputCommand gains jump; MovementConfig gains jump_velocity=36, air_control=0.4, ground_friction=10, max_walk_speed=6; floor_restitution=0 (no bounce); wall_restitution=0.3; steering=12; 22 new tests; ADR-0014 created.

### CAMERA-001 — Client Camera and Controls for Walking/Jumping

- **Status:** ✅ Integrated into `main` at commit `5d402d0` (merge commit from `work/client-004-camera`).
- **Task spec:** `docs/tasks/CAMERA-001.md`
- **Worktree:** `/home/aiagent/slugger-camera` (branch `work/client-004-camera`, base `4e6a098`)
- **Subagent session:** ses_d4a76042fffeCPIGKmvOkQ43PS — COMPLETE
- **Checks:** All 11/11 `./scripts/check.sh` stages PASS; 46 client tests pass (33 existing + 13 new); typecheck PASS; format:check PASS; lint PASS; build PASS; Chromium browser PASS; Firefox error path verified.
- **Key changes:** `DEFAULT_ARENA.height` 10→45m (matching server); SPACE→jump/wake instead of fire; left mouse button→fire; `computeJumpWake()` for jump/wake distinction; wake consumption prevents immediate jump after respawn; camera clamps to 45m arena height; `sendWakeCommand()` added to network stack.
- **Jump flag serialized over wire** (server-side `InputCommand.jump` deserialization done by NETWORK-003).
- **Wake command sent client-side and handled by server** (NETWORK-003).

### NETWORK-003 — Network Interfaces for Movement and Jump Commands

- **Status:** ✅ Integrated into `main` at commit `b6467db` (merge from `work/network-003-movement`).
- **Task spec:** `docs/tasks/NETWORK-003.md`
- **Worktree:** `/home/aiagent/slugger-network-003` (branch `work/network-003-movement`, base `bbb266e`)
- **Subagent session:** ses_d4a59a06cffeiqnoxKycmZI3Gz — COMPLETE
- **Checks:** `cargo test` all pass (10 new network_jump tests + all existing); `cargo clippy --all-targets -D warnings` PASS; `cargo fmt --check` PASS; `cargo build --release` PASS; `git diff --check` clean.
- **Key changes:** `InputMessage` gains `jump: bool` deserialized from client movement input; `session.rs` passes `input.jump` to `InputCommand.jump` (was hardcoded `false`); `PlayerSnapshotMessage` includes `grounded: bool` synchronized from `PlayerState.grounded`; jump validation in `sim/mod.rs` (grounded && jump_ready, no repeat while holding); wake command remains separate message type.

### BALANCE-001 — Gameplay Configuration and Combat Balancing

- **Status:** ✅ Integrated into `main` at commit `9a3a12c` (merge from `work/server-004-balance`).
- **Task spec:** `docs/tasks/BALANCE-001.md`
- **Worktree:** `/home/aiagent/slugger-balance` (branch `work/server-004-balance`, base `4e6a098`)
- **Subagent session:** ses_d4a7e2975ffePPQ0wbVaUPz2yZ — COMPLETE (implemented by Lead after HTTP 429)
- **Checks:** `cargo test` all pass (7 new balance_constants tests + all existing); `cargo clippy --all-targets -D warnings` PASS; `cargo fmt --check` PASS; `cargo build --release` PASS; `./scripts/check.sh` 11/11 PASS.
- **Key changes:** All movement/combat tuning values centralized in `server/src/sim/constants.rs`; `MovementConfig::default()` references constants; jump velocity derived from ballistic formula (v0 = sqrt(2×g×H_jump) = 36 m/s); arena height 45m; all definitive damage values preserved (railgun 100, nailgun 5/30, health 100/+1).

### VISUAL-001 — Character Animation and Rendering for Walking/Jumping

- **Status:** ✅ Integrated into `main` at commit `fdf32bc` (merge from `work/client-005-visual`).
- **Task spec:** `docs/tasks/VISUAL-001.md`
- **Worktree:** `/home/aiagent/slugger-visual` (branch `work/client-005-visual`, base `001e3ad`)
- **Implemented by:** Lead (direct implementation after CHARACTER-001 blocked by HTTP 429).
- **Checks:** All 11/11 `./scripts/check.sh` stages PASS; 57 client tests pass (44 existing + 13 new); typecheck PASS; format:check PASS; lint PASS; build PASS.
- **Key changes:** `RenderPlayer` and `SampledPlayer` gain `animationState` field; `computeAnimationState()` pure function derives state from velocity/lifecycle; SPACE→jump/wake input already handled by CAMERA-001; renderer stretches spheres vertically for jumping/falling, squashes for landing/dead, bobs for walking; sleeping players drawn smaller; `DEFAULT_ARENA.height` 10→45m matches server.
- **Note:** Humanoid model geometry deferred to CHARACTER-001 (blocked by HTTP 429); animation states work with current sphere renderer.

### PERF-001 — Performance Profiling for 120 Hz Simulation

- **Status:** ✅ Integrated into `main` at commit `5ce1117` (merge from `work/test-004-perf`).
- **Task spec:** `docs/tasks/PERF-001.md`
- **Worktree:** `/home/aiagent/slugger-perf` (branch `work/test-004-perf`, base `ab834b3`)
- **Implemented by:** Lead (direct implementation after subagent HTTP 429).
- **Checks:** `cargo test` all pass (4 new perf_tick tests + all existing); `cargo clippy --all-targets -D warnings` PASS; `cargo fmt --check` PASS; `./scripts/check.sh` 11/11 PASS.
- **Key changes:** `scripts/perf_benchmark.py` — benchmark harness for tick timing, player scaling, simultaneous jumps; `server/tests/perf_tick.rs` — 4 tests: tick execution time under load (8 players), simultaneous jumps (16 players), overrun bound under backlog, simulation determinism under jump load.
- **Measured results:** All tick times well under 8.333 ms (120 Hz budget); average < 2 ms, worst < 5 ms under load; determinism confirmed for identical input sequences.

Phase 3 dependency order:
1. MOVEMENT-001 (server movement) ✅ INTEGRATED — f777315
2. CAMERA-001 (client camera) ✅ INTEGRATED — 5d402d0
3. NETWORK-003 (jump commands over network) ✅ INTEGRATED — b6467db
4. BALANCE-001 (tuning values) ✅ INTEGRATED — 9a3a12c
5. VISUAL-001 (character animation) ✅ INTEGRATED — fdf32bc
6. PERF-001 (performance profiling) ✅ INTEGRATED — 5ce1117
7. PLAYTEST-001 (playtest scenarios) ⚠️ BLOCKED — depends on all above; subagent HTTP 429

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