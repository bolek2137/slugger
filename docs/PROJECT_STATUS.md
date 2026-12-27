# Project Status (Execution Ledger)

This is the authoritative execution ledger for SLUGGER. The Lead maintains it from actual Git state and command evidence.

**Last verified:** 2026-12-27 (Ledger updated by Lead to reflect actual Git state)

## Current phase / milestone

- **Phase:** Phase 2 — Gameplay and Character (humanoid hitboxes, projectiles, headshot audio).
- **Milestone:** MILESTONE-001 (verified) → MILESTONE-002 (in progress: two-client combat).
- **Status:** Phase 2 combat tasks (COMBAT-001, WEAPON-001, WEAPON-002, NETWORK-002, CLIENT-002) all merged into `main` at `4e6a098`. CHARACTER-001 and PROJECTILE-001 subagents launched. AUDIO-001 waiting on both.
- **Integration worktree:** `/home/aiagent/slugger-phase1` (at `4e6a098`, clean).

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
| CHARACTER-001 | ⚠️ Blocked | — | work/renderer-002-character |
| PROJECTILE-001 | ⚠️ Blocked | — | work/server-002-projectile |
| AUDIO-001 | ⏳ Waiting | — | work/client-003-audio |

### CHARACTER-001 — Humanoid Character Model with Head/Body Hitboxes

- **Status:** ⚠️ Blocked by provider HTTP 429 rate limits. Task spec and worktree ready; subagent cannot run.
- **Task spec:** `docs/tasks/CHARACTER-001.md`
- **Worktree:** `/home/aiagent/slugger-character` (branch `work/renderer-002-character`, base `4e6a098`)
- **Dependencies:** RENDERER-001, SIMULATION-001 (both complete).
- **Subagent sessions attempted:** ses_d4ab5b4e4ffeQ1pxfoXH3I7EM7 (429), ses_d4ab0f391ffeWLXNhbRGBv6sN7 (429)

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

## Phase 3 — Preparation in Progress

Per the Phase 3 Execution Directive, Phase 2 MILESTONE-002 acceptance cannot be claimed until CHARACTER-001, PROJECTILE-001 and AUDIO-001 are complete (blocked by provider HTTP 429 rate limits on subagents).

Phase 3 task specs created:
- `docs/tasks/MOVEMENT-001.md` — Server movement redesign: walking and jumping
- `docs/tasks/CAMERA-001.md` — Client camera and controls for walking/jumping
- `docs/tasks/BALANCE-001.md` — Gameplay configuration and combat balancing
- `docs/tasks/NETWORK-003.md` — Network interfaces for movement and jump commands
- `docs/tasks/VISUAL-001.md` — Character animation and rendering
- `docs/tasks/PLAYTEST-001.md` — Playtest scenarios and measurement
- `docs/tasks/PERF-001.md` — Performance profiling

Phase 3 worktrees created (all at `main` `4e6a098`):
- `/home/aiagent/slugger-movement` → `work/server-003-movement` (MOVEMENT-001) — ✅ COMPLETE at commit `f777315`. All 11/11 check.sh stages pass, 211 server tests pass. Ready for integration.
- `/home/aiagent/slugger-camera` → `work/client-004-camera` (CAMERA-001) — subagent session ses_d4aa60c73ffeS7pxaZhXokGE7Z: HTTP 429 rate limit (no changes committed).
- `/home/aiagent/slugger-balance` → `work/server-004-balance` (BALANCE-001) — waiting for MOVEMENT-001 integration.
- `/home/aiagent/slugger-network-003` → `work/network-003-movement` (NETWORK-003) — waiting for MOVEMENT-001 integration.

MOVEMENT-001 key changes (commit f777315):
- ARENA_HEIGHT 10 → 45 m; PlayerState gains grounded + jump_ready; InputCommand gains jump
- MovementConfig: jump_velocity=36, air_control=0.4, ground_friction=10, max_walk_speed=6; steering=12, wall_restitution=0.3, floor_restitution=0
- Floor stops + grounded=true (no bounce); ceiling stops upward (no bounce); walls reflect with restitution
- Jump only when grounded && jump_ready; jump_ready cleared on jump, re-armed on release
- 22 new tests, all 211 server tests pass, clippy/fmt/build all PASS, ./scripts/check.sh 11/11 PASS

Phase 3 dependency order:
1. MOVEMENT-001 (server movement) ✅ COMPLETE — needs integration to main
2. CAMERA-001 (client camera) — BLOCKED (HTTP 429), depends on MOVEMENT-001
3. NETWORK-003 (jump commands over network) — depends on MOVEMENT-001 — ready to launch
4. BALANCE-001 (tuning values) — depends on MOVEMENT-001 — ready to launch
5. VISUAL-001 (character animation) — depends on MOVEMENT-001 + CHARACTER-001
6. PLAYTEST-001 (playtest scenarios) — depends on all above
7. PERF-001 (performance profiling) — depends on all above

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