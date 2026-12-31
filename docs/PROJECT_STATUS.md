| Task | Status | Commit | Branch |
|------|--------|--------|--------|
| COMBAT-001 | ✅ Integrated | 513daaf | work/combat-001-health |
| WEAPON-001 | ✅ Integrated | 00c2eb0 | work/weapon-001-railgun |
| WEAPON-002 | ✅ Integrated | 25a2267 | work/weapon-002-nailgun |
| NETWORK-002 | ✅ Integrated | ad5e20f | work/network-002-combat |
| CLIENT-002 | ✅ Integrated | 240b568 | work/client-002-combat-ui |
| CHARACTER-001 | ✅ Integrated | 383e94a | work/renderer-002-character |
| PROJECTILE-001 | ✅ Integrated | 6b4f92f | work/server-002-projectile |
| PROJECTILE-HITBOX-001 | ✅ Integrated | e979014 | work/server-005-projectile-hitbox |
| AUDIO-001 | ✅ Integrated | 146e8cc | work/client-003-audio |
| MOVEMENT-001 | ✅ Integrated | f777315 | work/server-003-movement |
| NETWORK-003 | ✅ Integrated | b6467db | work/network-003-movement |
| CAMERA-001 | ✅ Integrated | 5d402d0 | work/client-004-camera |
| VISUAL-001 | ✅ Integrated | fdf32bc | work/client-005-visual |
| BALANCE-001 | ✅ Integrated | 5cea578 | work/server-004-balance |
| FIX-006 | ✅ Integrated | 882f774 | work/fix-006-player-snapshot-hud |
| PERF-001 | ✅ Integrated | ab834b3 | work/test-004-perf |
| PLAYTEST-001 | ✅ Integrated | 559d713 | work/test-003-playtest |
| INPUT-001 | ✅ Integrated | 56d266f | work/input-001-controls (merged to main) |
| RAILGUN-FEEDBACK-001 | ✅ Integrated | 908c735 | work/railgun-feedback-001 |
| FIX-009 | ✅ Integrated | 5c72681 | work/fix-009-railgun-beam-recovery |
| FIX-010 | ✅ Integrated | 5293321 | work/fix-010-railgun-beam-audio |
| BOT-001 | ✅ Integrated | 5a6f123 | work/bot-001-combat-scenarios |
| BOT-002 | ✅ Integrated | c02645f | work/bot-002-headshot-verification |
| FIX-011 | ✅ Integrated | 49a2bd3 | work/fix-011-responsive-walking |
| VISUAL-002 | ✅ Integrated | 45f0018 | work/visual-002-arena-materials |
| FIX-012 | ✅ Integrated | 4652b0b | work/fix-012-nailgun-path-parity |
| VISUAL-003 | ✅ Integrated | 3dfe25a | work/visual-003-humanoid-polish |
| FIX-013 | ✅ Integrated | 6f583f7 | work/fix-013-frame-pacing |
| BOT-003 | ✅ Integrated | da0adc2 | work/bot-003-practice-target |
| VISUAL-004 | ✅ Integrated | 5b55866 | work/visual-004-game-polish |
| FIX-014 | ✅ Integrated | 7ee344b | work/fix-014-join-reliability |
| VISUAL-005 | ✅ Integrated | 1aa90f2 | work/visual-005-eye-contact |
| FIX-015 | ✅ Integrated | 73755ff | work/fix-015-bot-lifecycle-scoreboard |
| FIX-016 | ✅ Integrated | 0f7280b | work/fix-016-combat-movement |
| FIX-017 | ✅ Integrated | 5e73a16 | work/fix-017-arena-cover |
| AUDIO-002 | ✅ Integrated | 2ca8f47 | work/audio-002-rewarding-sound |
| FIX-018 | ✅ Integrated | d1c998c | work/fix-018-feel-and-cover |
| FIX-019 | ✅ Integrated | b08a9d7 | work/fix-019-gameplay-bugs |
| FIX-020 | ✅ Integrated | d453849 | work/fix-020-gravity-projectile-path |
| FIX-021 | ✅ Integrated | 97e2810 | work/fix-021-nailgun-world-trajectory |
| FIX-022 | ✅ Integrated | ae5efc0 | work/fix-022-firing-snapshot |

## Release

| Version | Status | Commit | Branch | Notes |
|---------|--------|--------|--------|-------|
| 0.37.4 | ✅ Released/deployed | f24ed05 | main | FIX-022 generic firing-time snapshot architecture: server `FiringSnapshot` and client `captureFiringSnapshot` drive projectile spawn and railgun hitscan from immutable fire-time world origin/direction; movement and rotation regression matrix proves no post-fire trajectory changes; client mouse/camera/weapon tuning moved to `client/src/config.ts`. Client 138/138 tests, server 169 unit + integration suites, playtest helpers 20/20 and canonical/release validation passed; production Chromium verified 0.37.4, protocol 4, nailgun world-space velocity while strafing at 7.2 m/s, railgun trace stability after camera movement, and no console errors. |
| 0.37.1 | ✅ Released/deployed | 1124442 | main | FIX-019 gameplay bug fixes: 3.2 m jump with 2.7 m mountable cover; 20% faster movement; shared eye-origin/aim path for every weapon (no muzzle offset); queued jump presses so quick clicks while walking register; immediate local railgun feedback reconciled to authoritative results. Client 127/127 tests, server 163 unit + integration suites, playtest helpers 20/20 and canonical validation passed; Chromium verified speed, jump-on-box, weapon path parity and immediate feedback; production smoke confirms 0.37.1, protocol 4 and no console errors. |
| 0.37.0 | ✅ Released/deployed | 228036c | main | FIX-018 movement feel and cover presentation: slower mouse look, responsive walk cadence and verified camera-relative strafing; 2.8 m jump apex with gravity 55 m/s²; three 3.9 m dark-green outlined metal cover blocks. Client 124/124 tests, server 160 unit + integration suites, playtest helpers 20/20 and canonical validation passed. Chromium Playwright verified look/strafe/jump/walk and cover at all three locations with no console errors; production smoke test confirms version 0.37.0, protocol 4, connected play and no console errors. |
| 0.36.0 | ✅ Released/deployed | d381e30 | main | FIX-017 copper cover blocks: three 2.7 m server-authoritative obstacles with procedural copper texture; block player movement, railgun beams and nailgun projectiles; players can land on top. Client 118/118 tests and canonical validation passed; live screenshot confirms copper cover renders with no console errors. |
| 0.35.0 | ✅ Released/deployed | 10ff411 | main | AUDIO-002 rewarding synth sound palette: filtered/layered envelopes, gentle compression, redesigned weapon/damage/death/respawn/pickup cues, and a distinct headshot low-impact plus C-major reward chime. Client 114/114 tests and canonical validation passed; browser smoke test played all cues with no console errors. |
| 0.34.0 | ✅ Released/deployed | 423e6de | main | FIX-016 combat fixes: dead/sleeping players cannot fire, deterministic horizontal player-player collision, and immediate railgun fire with the 3-second recovery preserved. |
| 0.33.0 | ✅ Released/deployed | 2e2ef7b | main | VISUAL-005 eye contact and presentation: visor removed, eyes on face, protocol v4 cosmetic `aimYaw` synchronization for eye contact, bot faces nearest human, scoreboard enlarged to 440 px. Client 112/112 tests and canonical validation passed; live two-client verification confirms eye contact (dot ≈ 1.0), larger scoreboard and no console errors. |
| 0.32.0 | ✅ Released/deployed | c259c3c | main | VISUAL-004 humanoid polish (eyes/neck, grounded boots, procedural walk cycle, in-game WebGL scoreboard) and FIX-014 join reliability (three-human-plus-bot regression, one-shot cache-busting reload for stale clients after releases). Client 110/110 tests and canonical validation passed; live verification confirms 0.32.0, bot presence, in-game scoreboard pixels, no HTML scoreboard and no console errors. |
| 0.31.0 | ✅ Released/deployed | 70d3247 | main | BOT-003 server-managed practice bot: optional `practice_bot` config, stationary `BOT` using normal authoritative hitboxes/damage/lifecycle and existing 5-second respawn. Enabled in production config; protocol integration and browser verification passed. |
| 0.30.0 | ✅ Released/deployed | 9cdbe3f | main | FIX-013 FPS/frame pacing: 500 ms windowed FPS display, measured-delta cosmetic projectiles, and server-tick snapshot interpolation with slow clock-offset tracking and bounded 75 ms late-snapshot extrapolation. Client 100/100 tests and canonical validation passed; two-client browser verification showed stable ~60 FPS and ~1% steady-speed variation. |
| 0.29.0 | ✅ Released/deployed | 3b782fa | main | FIX-012 nailgun parity (eye/muzzle-origin projectiles, damage-driven HUD feedback, remote fire audio, remaining-health kill feedback, cadence rejection without disconnect) and VISUAL-003 polished 20-part humanoid with smooth ellipsoids, armor, visor, team shading, and movement-facing orientation. Browser verified; canonical validation passed. |
| 0.28.0 | ✅ Released/deployed | f0af07b | main | Previous release. |
| 0.24.0 | ✅ Released/deployed | 502467b | main | VISUAL-002: slimmer 12-sided rounded railgun beam with layered glow; procedural wood floor and sheet-metal walls; five ceiling industrial lights with point-light diffuse/specular lighting and analytic floor reflections. Browser verified; canonical validation passed. |
| 0.23.0 | ✅ Released/deployed | b4c69af | main | Responsive ground walking (FIX-011): steering acceleration and ground friction increased from 12/10 to 40/40 m/s²; max walk speed unchanged at 6 m/s. Release validation passed; nginx reloaded and server restarted. |
| 0.22.0 | ✅ Released/deployed | 08bc8a5 | main | Bot combat scenarios (BOT-001), visible railgun beam and confirmed-shot audio sync (FIX-010), eye-height trace and recovery cadence (FIX-009). Release script rebuilt client/server, deployed static assets, reloaded nginx, and restarted the authoritative server; all validation stages passed. |
| 0.7.0 | ✅ Released to `origin/main` | bb13b99 | main | Version bumped 0.6.0 → 0.7.0 via `scripts/release.sh --ship`; all 11 `check.sh` stages passed; server listen port moved to 10003 via `server/server.cfg` (not hardcoded); server binds to `0.0.0.0:10003` for remote client access; client `DEFAULT_SERVER_URL` changed to `ws://blaze.pl:10003` so remote browsers connect to the server (not their own localhost); client deployed to `https://blaze.pl/slugger/` via integrated release.sh deploy step; client/server version parity verified. Requires port `10003/TCP` open on firewall for remote clients. |
| 0.6.0 | ✅ Released to `origin/main` | 421e0e5 | main | Version bumped 0.5.0 → 0.6.0 via `scripts/release.sh --ship`; all 11 `check.sh` stages passed; `release.sh` now restarts the authoritative server after deploy so config changes (e.g. listen port) take effect; client/server version parity verified. |
| 0.5.0 | ✅ Released to `origin/main` | c526062 | main | Version bumped 0.4.0 → 0.5.0 via `scripts/release.sh --ship`; server binds to `0.0.0.0:10003` for remote client access; client deployed to `https://blaze.pl/slugger/`; client/server version parity verified. |
| 0.4.0 | ✅ Released to `origin/main` | 964cb25 | main | Version bumped 0.3.0 → 0.4.0 via `scripts/release.sh --ship`; all 11 `check.sh` stages passed; client deployed to `https://blaze.pl/slugger/`; client/server version parity verified. |

### CHARACTER-001 — Humanoid Character Model with Head/Body Hitboxes

- **Status:** ✅ Integrated into `main` at commit `383e94a` (merge from `work/renderer-002-character`).
- **Task spec:** `docs/tasks/CHARACTER-001.md`
- **Worktree:** `/home/aiagent/slugger-character` (branch `work/renderer-002-character`, base `63389dd`)
- **Dependencies:** RENDERER-001, SIMULATION-001 (both complete).
- **Checks:** `cargo test` 230+ pass, `cargo clippy --all-targets -D warnings` PASS, `cargo fmt --check` PASS, `cargo build --release` PASS; `npm test` 57 pass, `format:check` PASS, `lint` PASS, `build` PASS; `./scripts/check.sh` 11/11 PASS.
- **Key changes:** `RenderPlayer`/`SampledPlayer` gain `hitbox` rendering; `DamageEvent.hit_location` (`Head` | `Body`); `HitboxConfig` constants; `Hitbox`/`PlayerHitboxes` types; `compute_player_hitboxes()` returns `None` for sleeping/dead; railgun uses hitboxes; nailgun differentiates head (30) vs body (5) damage.

### PROJECTILE-001 — Server-Authoritative Projectile System with Swept Collision

- **Status:** ✅ Integrated into `main` at commit `6b4f92f` (merge from `work/server-002-projectile`).
- **Task spec:** `docs/tasks/PROJECTILE-001.md`
- **Worktree:** `/home/aiagent/slugger-projectile` (branch `work/server-002-projectile`, base `63389dd`)
- **Dependencies:** CHARACTER-001 (provides `hit_location` interface), COMBAT-001, WEAPON-001/002, NETWORK-002 (all complete).
- **Checks:** `cargo test` all pass, `cargo clippy --all-targets -D warnings` PASS, `cargo fmt --check` PASS, `cargo build --release` PASS; `./scripts/check.sh` 11/11 PASS.
- **Key changes:** Swept segment-vs-hitbox collision in `projectile.rs`; `ProjectileHit.hit_location` field; headshot=30 HP / body=5 HP damage differentiation; sleeping players cannot be hit; wall occlusion; `ProjectileSpawn`/`ProjectileImpact` protocol messages.

### PROJECTILE-HITBOX-001 — Projectile Collision, Hitboxes and Edge Cases

- **Status:** ✅ Integrated into `main` at commit `e979014` (merge from `work/server-005-projectile-hitbox`).
- **Task spec:** `docs/tasks/PROJECTILE-HITBOX-001.md`
- **Worktree:** `/home/aiagent/slugger-projectile-hitbox` (branch `work/server-005-projectile-hitbox`)
- **Dependencies:** CHARACTER-001 ✅, PROJECTILE-001 ✅ — both complete.
- **Checks:** `cargo test` 234+ pass, `cargo clippy --all-targets -D warnings` PASS, `cargo fmt --check` PASS, `cargo build --release` PASS; `npm test` 57 pass, `format:check` PASS, `lint` PASS, `build` PASS; `./scripts/check.sh` 11/11 PASS.
- **Key changes:** Swept segment-vs-hitbox nailgun projectile collision; swept segment-vs-wall collision; projectile position set to actual impact point; earliest collision wins (wall or player); head/body hitbox differentiation; sleeping/dead players excluded; projectile owner excluded; range/lifetime clipping; 26 projectile unit tests including edge cases (tangent, zero-length segment, wall corner, ceiling collision); Dev-only hitbox visualization toggle (head=cyan, body=orange, 'H' key); performance benchmarks: tick time < 2 ms avg, < 5 ms worst under 8-player load; 4 perf tests pass.

### AUDIO-001 — Headshot Bone-Crunch Sound

- **Status:** ✅ Integrated into `main` at commit `146e8cc` (merge from `work/client-003-audio`).
- **Task spec:** `docs/tasks/AUDIO-001.md`
- **Worktree:** `/home/aiagent/slugger-audio` (branch `work/client-003-audio`)
- **Dependencies:** CHARACTER-001 ✅, PROJECTILE-001 ✅, NETWORK-002 ✅, CLIENT-002 ✅ — all complete.
- **Checks:** `npm --prefix client run test` passes, `cargo test` passes, `./scripts/check.sh` 11/11 PASS.
- **Key changes:** `playHeadshotSound()` added to combat audio; Web Audio API synthesis (oscillator + noise burst, no external assets); `DamageEvent.hit_location = Head` triggers bone-crunch sound; purely cosmetic; server decides all outcomes.

### MOVEMENT-001 — Server Movement Redesign (Walking and Jumping)

- **Status:** ✅ Integrated into `main` at commit `f777315` (merge via `work/phase-1-integration` e8833a0).
- **Task spec:** `docs/tasks/MOVEMENT-001.md`
- **Worktree:** `/home/aiagent/slugger-movement` (branch `work/server-003-movement`, base `63389dd`)
- **Dependencies:** SIMULATION-001 (complete).
- **Checks:** Included in `main`'s green `./scripts/check.sh` run (server fmt/clippy/test/release-build, client build/test, version parity all PASS).
- **Key changes:** Replaced bouncing movement with conventional WASD ground walking + SPACE jumping (one jump per press, only when grounded); `PlayerState` tracks `grounded`/`jump_ready` server-authoritatively; floor contact stops without bounce; ceiling kills upward velocity; walls reflect with restitution; ground friction brings player to a complete stop; air control scales airborne steering; jump velocity derived from ballistic formula for 20× character height (36 m apex); 120 Hz fixed timestep.

### NETWORK-003 — Movement Input Serialization and Grounded Sync

- **Status:** ✅ Integrated into `main` at commit `b6467db` (branch `work/network-003-movement`).
- **Task spec:** `docs/tasks/NETWORK-003.md`
- **Worktree:** `/home/aiagent/slugger-network-003` (branch `work/network-003-movement`, base `63389dd`)
- **Dependencies:** NETWORK-002, MOVEMENT-001 (complete).
- **Checks:** Included in `main`'s green `./scripts/check.sh` run.
- **Key changes:** Deserialize jump flag from client movement input; sync grounded state in snapshots; `InputCommand` carries a discrete `jump` boolean; network jump protocol tests.

### CAMERA-001 — Client Camera and Controls for Walking/Jumping

- **Status:** ✅ Integrated into `main` at commit `5d402d0` (branch `work/client-004-camera`).
- **Task spec:** `docs/tasks/CAMERA-001.md`
- **Worktree:** `/home/aiagent/slugger-camera` (branch `work/client-004-camera`, base `4e6a098`)
- **Dependencies:** MOVEMENT-001, CLIENT-002 (complete).
- **Checks:** Included in `main`'s green `./scripts/check.sh` run (client fmt/lint/test/build, version parity PASS).
- **Key changes:** SPACE → jump when active/grounded, wake when sleeping (wake input consumed so it does not immediately jump after respawn); left mouse button → fire selected weapon; third-person camera follows character through 36 m jump apex/descent without clipping; camera clamped to taller arena bounds; mouse-look aim preserved.

### VISUAL-001 — Character Animation and Rendering for Walking/Jumping

- **Status:** ✅ Integrated into `main` at commit `fdf32bc` (branch `work/client-005-visual`).
- **Task spec:** `docs/tasks/VISUAL-001.md`
- **Worktree:** `/home/aiagent/slugger-visual` (branch `work/client-005-visual`, base `4e6a098`)
- **Dependencies:** MOVEMENT-001, CAMERA-001, CHARACTER-001 (complete).
- **Checks:** Included in `main`'s green `./scripts/check.sh` run (client fmt/lint/test/build, version parity PASS).
- **Key changes:** Character animation states (idle, walking, jumping, falling, landing, death, sleeping) derived from sampled velocity/lifecycle; character orientation follows movement; sleeping players visually distinct; railgun/headshot hit feedback; health above 100 HP displayed; crosshair feedback; arena rendered at taller height; WebGL2 + regl, no per-frame allocation.

### BALANCE-001 — Gameplay Configuration and Combat Balancing

- **Status:** ✅ Integrated into `main` at commit `5cea578` (branch `work/server-004-balance`).
- **Task spec:** `docs/tasks/BALANCE-001.md`
- **Worktree:** `/home/aiagent/slugger-balance` (branch `work/server-004-balance`, base `4e6a098`)
- **Dependencies:** MOVEMENT-001 (complete).
- **Checks:** `cargo test` PASS, `cargo clippy ... -D warnings` PASS, `cargo fmt --check` PASS, `cargo build --release` PASS, `./scripts/check.sh` PASS.
- **Key changes:** All movement/combat tuning values centralized in `server/src/sim/constants.rs` with documented rationale; jump velocity derived from `v0 = sqrt(2 × g × H)` ballistic formula; definitive damage values unchanged (railgun 100/instant headshot kill, nailgun 5/30, spawn/respawn 100 HP, pickup +1 HP no cap); `docs/GAME_RULES.md` updated; balance unit/integration tests (`tests/balance_constants.rs`).

### FIX-006 — Send Authoritative Player HUD Fields in Snapshots

- **Status:** ✅ Integrated into `main` at commit `882f774` (branch `work/fix-006-player-snapshot-hud`, merge `5781ff0`).
- **Task spec:** `docs/tasks/FIX-006.md`
- **Worktree:** `/home/aiagent/slugger-hudfix` (branch `work/fix-006-player-snapshot-hud`, base `4e6a098`)
- **Dependencies:** COMBAT-001, CHARACTER-001 (complete).
- **Checks:** Included in `main`'s green `./scripts/check.sh` run.
- **Key changes:** Authoritative player HUD fields (health, weapon, lifecycle) sent in snapshots so the client can render HUD/crosshair from server truth rather than client prediction.

### PERF-001 — Release Automation

- **Status:** ✅ Integrated into `main` at commit `ab834b3` (branch `work/test-004-perf`).
- **Task spec:** `docs/tasks/PERF-001.md`
- **Worktree:** `/home/aiagent/slugger-perf` (branch `work/test-004-perf`)
- **Checks:** `ci` release script added; included in `main`'s green `./scripts/check.sh` run.
- **Key changes:** Added `scripts/release.sh` for version bump and push automation.

### PLAYTEST-001 — Playtest Scenarios and Measurement for Phase 3

- **Status:** ✅ Integrated into `main` at commit `559d713` (branch `work/test-003-playtest`).
- **Task spec:** `docs/tasks/PLAYTEST-001.md`
- **Worktree:** `/home/aiagent/slugger-playtest` (branch `work/test-003-playtest`, base `4e6a098`)
- **Dependencies:** MOVEMENT-001, CAMERA-001, NETWORK-003, BALANCE-001, VISUAL-001 (all complete).
- **Checks:** Included in `main`'s green `./scripts/check.sh` run; playtest harness `scripts/playtest.py` added (local/manual, not a CI gate).
- **Key changes:** Two-real-browser playtest harness measuring movement and combat metrics (walking speed, jump apex, hit rates, lifespan, tick overruns); `scripts/playtest_test.py` unit tests; `docs/TESTING.md` playtest procedures; results written to `playtest_results.json`.

### INPUT-001 — Correct SLUGGER Controls and End-to-End Input Handling

- **Status:** ✅ Integrated on branch `work/input-001-controls` (not yet merged to `main`).
- **Task spec:** `docs/tasks/INPUT-001.md`
- **Worktree:** `/home/aiagent/slugger-input` (branch `work/input-001-controls`, base `bb699af`)
- **Dependencies:** COMBAT-001, WEAPON-001, WEAPON-002, MOVEMENT-001, NETWORK-002, NETWORK-003 (all complete).
- **Checks:** `./scripts/check.sh` 11/11 PASS; `cargo test` 140 pass; `cargo clippy -D warnings` PASS; `cargo fmt --check` PASS; `cargo build --release` PASS; `npm run test` 68 pass; `npm run typecheck` PASS; `npm run format:check` PASS; `npm run lint` PASS; `npm run build` PASS.
- **Key changes:** Canonical controls: Mouse 1 = fire, Mouse 2 = jump, Space = wake/respawn (sleeping/dead only), WASD = movement. Removed Space-as-jump binding. Protocol version bumped 2→3 (new `wakeCommand` message). Server: Dead→Sleeping transition on death, auto-respawn after SLEEPING_MAX_MS (5 s), wake command respawns early with dedup, `respawn_player` accepts Sleeping. Client: edge-detected Mouse 2 jump, edge-detected Space wake, context menu suppression, focus loss clears all input state. Tests: client unit tests for input mapping, server unit tests for jump/wake/sleeping lifecycle, protocol tests for wake command decode, browser verification procedure added to docs/TESTING.md.

### RAILGUN-FEEDBACK-001 — Railgun Recovery and Quake-Style Shot Trace

- **Status:** ✅ Integrated into `main` via merge commit `908c735`; follow-up fixes tracked as FIX-009.
- **Task spec:** `docs/tasks/RAILGUN-FEEDBACK-001.md`
- **Worktree:** `/home/aiagent/slugger-railgun-feedback` (branch `work/railgun-feedback-001`, base `d0cdc55`)
- **Source/decision:** Recovery duration = **3000 ms (3 s, 360 ticks @ 120 Hz)** per user instruction (2026-12-27); documented as `RAILGUN_RECOVERY_MS`.
- **Key changes:** Server railgun has distinct post-shot recovery (`RAILGUN_RECOVERY_MS`, tick-based) and rejects fire during recovery; shot result protocol includes authoritative `shooterId/weaponId/origin/end` for trace rendering; world broadcasts shot/damage/death events for railgun fire; client renders 1s fading beam traces (core + glow) from server shot results.
- **Checks:** `cargo test --manifest-path server/Cargo.toml` PASS (includes new railgun recovery tests); `npm --prefix client run typecheck` PASS; `npm --prefix client run test` PASS. Full `./scripts/check.sh` and browser multiplayer verification still to run before integration.

### FIX-009 — Railgun Trace Origin and Recovery Cadence

- **Status:** ✅ Integrated into `main` at merge commit `5c72681` (branch commit `c7a66ef`).
- **Task spec:** `docs/tasks/FIX-009.md`
- **Worktree:** `/home/aiagent/slugger-railgunfix` (branch `work/fix-009-railgun-beam-recovery`, base `ff642aa`)
- **Goal:** Trace from the authoritative eye/aim line so shooter and observers see the same beam; preserve the 2 s charge while allowing it to complete during the 3 s recovery lockout.
- **Key changes:** Eye-height authoritative shot origin; railgun charge restarts immediately after a confirmed shot instead of waiting for recovery to end.
- **Checks:** `cargo test --manifest-path server/Cargo.toml --test railgun_network_integration` PASS; `cargo test --manifest-path server/Cargo.toml --test railgun --test combat_network_protocol --test railgun_network_integration` PASS; `./scripts/check.sh` 11/11 PASS.

### FIX-010 — Visible Railgun Beam and Confirmed-Shot Audio Sync

- **Status:** ✅ Integrated into `main` at merge commit `5293321` (branch commit `b7d0809`).
- **Task spec:** `docs/tasks/FIX-010.md`
- **Worktree:** `/home/aiagent/slugger-beamfix` (branch `work/fix-010-railgun-beam-audio`, base `031d524`)
- **Goal:** Render the authoritative beam reliably in WebGL and play the discharge sound from the same confirmed `shotResult` event.
- **Key changes:** Preallocated beam vertex buffer with `subdata` updates (fixes stale regl VAO); four-sided tube geometry visible to the shooter; near-camera visual start offset; event-driven sound with user-gesture audio unlock.
- **Checks:** Browser verification: visible beam on confirmed shot, observer receives the same shot, no discharge on charging/rejected clicks, one discharge on confirmation, no console errors. `npm --prefix client run typecheck` PASS; `npx vitest run src/combat src/network src/renderer` 41/41 PASS; `./scripts/check.sh` 11/11 PASS.

### BOT-001 — Two-Bot Combat Scenarios and Data Capture

- **Status:** ✅ Integrated into `main` at merge commit `5a6f123` (branch commit `1ad1bc0`).
- **Task spec:** `docs/tasks/BOT-001.md`
- **Worktree:** `/home/aiagent/slugger-bots` (branch `work/bot-001-combat-scenarios`, base `db0db56`)
- **Goal:** Run repeatable two-bot fights over the real WebSocket protocol and capture authoritative data for combat/hitbox analysis.
- **Key changes:** Reusable bot/server/recorder helpers; railgun body-hit, headshot, and head-miss scenarios; a 6-second free fight with a railgun bot and a nailgun bot; JSONL and summary output under `target/bot-combat/`.
- **Checks:** All four scenarios pass individually and together; free-fight data shows railgun/nailgun shots, projectile spawns, hits, damage, death, and no unmatched railgun hits. `cargo clippy --manifest-path server/Cargo.toml --test bot_combat -- -D warnings` PASS; `./scripts/check.sh` 11/11 PASS.

### BOT-002 — Hitbox Surface and Headshot Instant-Death Verification

- **Status:** ✅ Integrated into `main` at merge commit `c02645f` (branch commit `7903b80`).
- **Task spec:** `docs/tasks/BOT-002.md`
- **Worktree:** `/home/aiagent/slugger-botcheck` (branch `work/bot-002-headshot-verification`, base `00176e4`)
- **Goal:** Prove bot logs show correct hitbox-surface registration and same-tick railgun headshot death.
- **Key changes:** Headshot scenario now waits for and records the death event, asserts death serverTick equals the 100-damage event tick, and includes it in the summary; body/head scenarios assert full 3D endpoint distance against the authoritative hitbox radii.
- **Checks:** Body endpoint distance 0.7500 m (0.75 m body radius); head endpoint distance 0.3000 m (0.30 m head radius); headshot damage 100, remaining health 0, death at the same tick; miss has no damage. `cargo test --manifest-path server/Cargo.toml --test bot_combat -- --nocapture` PASS; `./scripts/check.sh` 11/11 PASS.

### FIX-011 — Responsive Ground Walking

- **Status:** ✅ Integrated into `main` at merge commit `49a2bd3` (branch commit `6b3e8fe`).
- **Task spec:** `docs/tasks/FIX-011.md`
- **Worktree:** `/home/aiagent/slugger-movement-feel` (branch `work/fix-011-responsive-walking`, base `c15eb97`)
- **Goal:** Reduce time-to-speed and stopping time while keeping the 6 m/s cap and server-authoritative movement.
- **Key changes:** Steering acceleration 12 → 40 m/s² and ground friction 10 → 40 m/s²; new regression tests bound both transitions to 24 ticks (0.2 s) at 120 Hz.
- **Checks:** Movement tests pass (time-to-max and time-to-stop bounded to 24 ticks / 0.2 s). `cargo test --manifest-path server/Cargo.toml --test movement_walk --test movement_jump --test simulation_movement` PASS; `./scripts/check.sh` 11/11 PASS.

### VISUAL-002 — Rounded Beam and Industrial Arena Materials

- **Status:** ✅ Integrated into `main` at merge commit `45f0018` (branch commit `e83bf59`).
- **Task spec:** `docs/tasks/VISUAL-002.md`
- **Worktree:** `/home/aiagent/slugger-visual2` (branch `work/visual-002-arena-materials`, base `da16376`)
- **Goal:** Slim rounded glowing railgun beam; procedural wood floor, sheet-metal walls, ceiling industrial lights, and reflective lighting.
- **Key changes:** 12-sided beam tube with smaller core and layered glow; generated wood/metal textures; UV/material arena data; five emissive ceiling fixtures with point-light diffuse/specular lighting and analytic floor reflections.
- **Checks:** Typecheck/lint/renderer tests pass (16 tests). Browser verification shows wood floor, metal walls, visible warm ceiling fixtures, no console errors, and a smaller round beam. `./scripts/check.sh` 11/11 PASS.

### FIX-012 — Nailgun Path Parity with Railgun

- **Status:** ✅ Integrated into `main` at merge commit `4652b0b` (branch commit `a639325`).
- **Task spec:** `docs/tasks/FIX-012.md`
- **Worktree:** `/home/aiagent/slugger-nailgun-parity` (branch `work/fix-012-nailgun-path-parity`, base `754e625`)
- **Goal:** Align nailgun origin and feedback with the railgun while keeping nailgun cadence/physics/damage server-authoritative.
- **Key changes:** Eye-height projectile origin plus 0.5 m muzzle offset; nailgun HUD waits for damage instead of fire-time miss; remote nailgun fire audio; remaining-health-based kill feedback; local health bar no longer changes when another player is hit; cadence rejection no longer disconnects.
- **Checks:** Targeted nailgun/projectile tests and client tests pass, including same-tick cadence rejection without disconnect and eye/muzzle spawn position. `./scripts/check.sh` 11/11 PASS.

### VISUAL-003 — Humanoid Model Polish

- **Status:** ✅ Integrated into `main` at merge commit `3dfe25a` (branch commit `0d28d2d`).
- **Task spec:** `docs/tasks/VISUAL-003.md`
- **Worktree:** `/home/aiagent/slugger-humanoid` (branch `work/visual-003-humanoid-polish`, base `dee72c9`)
- **Goal:** Replace the six-cube humanoid with a smoother, more readable multi-part model while preserving authoritative hitboxes.
- **Key changes:** 20 cosmetic parts with smooth ellipsoids and structured armor/boots; team-shaded armor, skin tones, visor; movement-facing yaw; preserved animation states and hitbox debug rendering.
- **Checks:** Typecheck/lint/renderer tests pass (21 tests). Browser two-client verification shows the model at multiple angles with no console errors. `./scripts/check.sh` 11/11 PASS.

### FIX-013 — FPS Counter and Frame Pacing

- **Status:** ✅ Integrated into `main` at merge commit `6f583f7` (branch commit `74f9de5`); released and deployed as **0.30.0** at release commit `9cdbe3f`.
- **Task spec:** `docs/tasks/FIX-013.md`
- **Worktree:** `/home/aiagent/slugger-frame-pacing` (branch `work/fix-013-frame-pacing`, base `742c518`)
- **Goal:** Stabilize FPS reporting and smooth cosmetic/player presentation without changing authoritative simulation.
- **Key changes:** 500 ms windowed FPS publication; measured frame-delta projectile integration; server-tick snapshot interpolation with slow clock-offset tracking and bounded 75 ms late-snapshot extrapolation.
- **Checks:** Client tests 100/100, typecheck/lint/format/build pass; `./scripts/check.sh` 11/11 PASS. Two-client Chromium/SwiftShader verification at 320×180 reports stable ~60 FPS with no console errors. Steady-speed variation fell from 8.74% (remote) / 7.12% (local) on `main` to 1.06% / 0.96%; max sampled frame step fell from ~0.132 m to ~0.106 m. Release 0.30.0 validation/deploy/restart passed.

### BOT-003 — Server Practice Bot Target

- **Status:** ✅ Integrated into `main` at merge commit `da0adc2` (branch commit `d8069ad`); released and deployed as **0.31.0** at release commit `70d3247`.
- **Task spec:** `docs/tasks/BOT-003.md`
- **Worktree:** `/home/aiagent/slugger-practice-bot` (branch `work/bot-003-practice-target`, base `f7d2328`)
- **Goal:** Add a server-managed practice target that appears in snapshots and can be shot with normal authoritative weapons.
- **Key changes:** Optional `practice_bot` config / `SLUGGER_PRACTICE_BOT`; reserved server-owned player `BOT` with normal hitboxes/damage/lifecycle, stationary maintenance and existing 5-second respawn; production config enables it.
- **Checks:** Server tests 153 unit + all integration suites pass; clippy `-D warnings` PASS; protocol integration test proves the bot appears and takes nailgun damage. Browser verification confirms BOT visible, nailgun damage 5 (95 remaining), railgun death and respawn, no console errors. `./scripts/check.sh` 11/11 PASS. Release 0.31.0 deployed and live browser verification confirms the bot is present with no console errors.

### VISUAL-004 — Model Detail, Grounding, Walk Cycle and In-Game Scoreboard

- **Status:** ✅ Integrated into `main` at merge commit `5b55866` (branch commit `4cd618c`); released and deployed as **0.32.0** at release commit `c259c3c`.
- **Task spec:** `docs/tasks/VISUAL-004.md`
- **Worktree:** `/home/aiagent/slugger-polish` (branch `work/visual-004-game-polish`, base `0342abc`)
- **Goal:** Improve humanoid presentation and render the scoreboard inside the game frame.
- **Key changes:** Eyes and refined neck; boot-grounded leg proportions; smoothed procedural leg/arm walk cycle; WebGL scoreboard overlay rasterized from an offscreen canvas, with HTML scoreboard CSS/DOM path removed.
- **Checks:** Client tests 105/105, typecheck/lint/format/build pass; `./scripts/check.sh` 11/11 PASS. Browser screenshots contain the in-game scoreboard and no console errors; boot grounding and limb motion covered by unit tests.

### FIX-014 — Three-Player Join Reliability

- **Status:** ✅ Integrated into `main` at merge commit `7ee344b` (branch commit `fb57437`); released and deployed as **0.32.0** at release commit `c259c3c`.
- **Task spec:** `docs/tasks/FIX-014.md`
- **Worktree:** `/home/aiagent/slugger-joinfix` (branch `work/fix-014-join-reliability`, base `5b55866`)
- **Goal:** Ensure three or more players can join reliably, including stale clients after a release.
- **Key changes:** Three-human-plus-bot protocol regression test; one-shot cache-busting reload with five-minute session cooldown on product/protocol version mismatch, preserving `?server=`.
- **Checks:** Three-client capacity test and browser verification pass (IDs 1/2/3 plus BOT). Client tests 110/110, typecheck/lint/format pass; `./scripts/check.sh` 11/11 PASS.

### VISUAL-005 — Eye Contact, Clean Head and Larger Scoreboard

- **Status:** ✅ Integrated into `main` at merge commit `1aa90f2` (branch commit `5107f65`); released and deployed as **0.33.0** at release commit `2e2ef7b`.
- **Task spec:** `docs/tasks/VISUAL-005.md`
- **Worktree:** `/home/aiagent/slugger-eyes` (branch `work/visual-005-eye-contact`, base `5b497e6`)
- **Goal:** Remove the visor block, place eyes correctly, synchronize facing for eye contact, and enlarge the in-game scoreboard.
- **Key changes:** Visor removed; protocol v4 adds cosmetic `aimYaw` to input/snapshots; server stores per-player facing and bot tracks nearest human; renderer converts camera yaw to model-facing yaw; scoreboard enlarged to 440 px.
- **Checks:** Client tests 112/112, server tests/clippy pass, three-player capacity test passes, `./scripts/check.sh` 11/11 PASS. Browser verification confirms both players' models face each other (dot ≈ 1.0), enlarged scoreboard pixels, no HTML scoreboard and no console errors.

### FIX-015 — Practice Bot Lifecycle and Scoreboard Font Size

- **Status:** ✅ Integrated into `main` at merge commit `73755ff` (branch commit `97f0c16`).
- **Task spec:** `docs/tasks/FIX-015.md`
- **Worktree:** `/home/aiagent/slugger-bot-scoreboard` (branch `work/fix-015-bot-lifecycle-scoreboard`, base `b85caa9`)
- **Goal:** Remove the practice bot when a second human joins and make scoreboard text larger without changing its 300 px panel size.
- **Key changes:** World syncs bot presence against human session count; bot leaves at two humans and returns for solo play; scoreboard title/subtitle/row fonts increased while width stays 300 px.
- **Checks:** Bot lifecycle and capacity tests pass; browser verification confirms solo bot, removal on second human, return after departure, and no console errors. `./scripts/check.sh` 11/11 PASS.

### FIX-016 — Combat State, Player Collision and Instant Railgun Fire

- **Status:** ✅ Integrated into `main` at merge commit `0f7280b` (branch commit `a78d075`).
- **Task spec:** `docs/tasks/FIX-016.md`
- **Worktree:** `/home/aiagent/slugger-combatfix2` (branch `work/fix-016-combat-movement`, base `8b9b60a`)
- **Goal:** Prevent dead/sleeping fire, stop player overlap, and make the railgun fire immediately.
- **Key changes:** Server lifecycle gate for railgun/nailgun; deterministic horizontal player-player collision in the fixed simulation; railgun charge gate removed while 3-second recovery remains authoritative.
- **Checks:** Client 114/114, server 156 unit + integration suites pass, `./scripts/check.sh` 11/11 PASS. Browser verification confirms immediate railgun fire (shot result without charge delay), bot death/respawn and no console errors; collision and dead-fire covered by simulation/unit tests.

### AUDIO-002 — Rewarding Synth Sound Palette

- **Status:** ✅ Integrated into `main` at merge commit `2ca8f47` (branch commit `d0b2155`); released and deployed as **0.35.0** at release commit `10ff411`.
- **Task spec:** `docs/tasks/AUDIO-002.md`
- **Worktree:** `/home/aiagent/slugger-audio2` (branch `work/audio-002-rewarding-sound`, base `423e6de`)
- **Goal:** Make synthesized combat audio more pleasant and impactful, with a distinct headshot reward cue.
- **Key changes:** Filtered/layered envelopes and gentle compression; redesigned weapon, damage, death, respawn and pickup sounds; headshot combines a low impact with a C-major chime.
- **Checks:** Client tests 114/114, typecheck/lint/format pass, `./scripts/check.sh` 11/11 PASS. Browser smoke test played every cue with no console errors.

### FIX-017 — Copper Cover Blocks

- **Status:** ✅ Integrated into `main` at merge commit `5e73a16` (branch commit `3e8e98e`); released and deployed as **0.36.0** at release commit `d381e30`.
- **Task spec:** `docs/tasks/FIX-017.md`
- **Worktree:** `/home/aiagent/slugger-cover` (branch `work/fix-017-arena-cover`, base `7f8c93c`)
- **Goal:** Add three copper-metal cover boxes that block movement and both weapons.
- **Key changes:** Shared obstacle definitions; server-authoritative sphere/AABB player collision and swept projectile/ray blocking; production config populates obstacles; procedural copper-textured box renderer.
- **Checks:** Client tests 118/118, server 156 unit + integration suites pass; `./scripts/check.sh` 11/11 PASS. Browser screenshot shows copper cover with no console errors; movement/hitscan/projectile blocking covered by tests.

### FIX-018 — Movement Feel and Cover Presentation

- **Status:** ✅ Integrated into `main` at merge commit `8dcdca3` (final branch commit `d1c998c`); released and deployed as **0.37.0** at release commit `228036c`.
- **Task spec:** `docs/tasks/FIX-018.md`
- **Worktree:** `/home/aiagent/slugger-polish2` (branch `work/fix-018-feel-and-cover`, base `b7ce80b`)
- **Goal:** Slow mouse look, improve walk cadence and confirm strafing, tune the jump to a 2.8 m apex with faster gravity, and make cover taller dark-green outlined metal.
- **Key changes:** `LOOK_SENSITIVITY` 0.0022 → 0.0015; walk phase rate 12 rad/s and blend response 16; camera-relative strafe tests; jump apex 2.8 m with gravity 55 m/s² and jump velocity 17.549929 m/s; cover height 3.9 m with a refined dark-green metal texture and dark edge outlines; playtest jump expectations updated to the new tuning.
- **Checks:** `./scripts/check.sh` 11/11 PASS; client 124/124 tests, server 160 unit tests plus all integration suites; `python3 scripts/playtest_test.py` 20/20 PASS. Chromium Playwright verification passed mouse-look (0.15 rad per 100 counts), D/A strafe (±6 m/s camera-right), 2.8 m jump tuning (2.72 m sampled from interpolated 30 Hz snapshots), walk/idle animation, and dark-green outlined cover at all three locations with no console errors. Firefox WebGL2 remains unavailable in the headless environment; Chromium and error-UI smoke checks pass.

### FIX-019 — Jump, Movement, Weapon Path and Fire Input Fixes

- **Status:** ✅ Integrated into `main` at merge commit `6724ea8` (branch commit `b08a9d7`); released and deployed as **0.37.1** at release commit `1124442`.
- **Task spec:** `docs/tasks/FIX-019.md`
- **Worktree:** `/home/aiagent/slugger-bugs` (branch `work/fix-019-gameplay-bugs`, base `73b9e65`)
- **Goal:** Make cover mountable, increase movement speed 20%, unify weapon paths, preserve quick jump presses, and remove perceived railgun fire delay.
- **Key changes:** Jump apex 3.2 m; cover 2.7 m so a 2.8 m jump would clear it; walk speed 7.2 m/s with 48 m/s² steering/friction; shared eye-origin/aim weapon ray with no muzzle offset; queued jump presses; immediate local railgun feedback reconciled to authoritative results.
- **Checks:** `./scripts/check.sh` 11/11 PASS on branch, `main`, and the 0.37.1 release; client 127/127 tests, server 163 unit + integration suites, playtest helpers 20/20 PASS. Chromium verified 7.2 m/s walking, quick-jump while walking, jumping onto cover, matching nailgun spawn/shot origins, immediate railgun beam under delayed confirmation, and no console errors. Production smoke test at 0.37.1 connects with protocol 4 and no console errors.

### FIX-020 — Gravity and Projectile Trajectory Fixes

- **Status:** ✅ Integrated into `main` at merge commit `f2115da` (branch commit `d453849`); released and deployed as **0.37.2** at release commit `ace05a5`.
- **Task spec:** `docs/tasks/FIX-020.md`
- **Worktree:** `/home/aiagent/slugger-bugs2` (branch `work/fix-020-gravity-projectile-path`, base `f4e6d15`)
- **Goal:** Reduce gravity 20%, keep the 3.2 m jump apex, stop cosmetic nailgun projectiles at cover, and keep strafing shots on the crosshair.
- **Key changes:** Gravity 55 → 44 m/s² with jump velocity retuned to 16.780942 m/s; server and client projectiles inherit horizontal shooter velocity; cosmetic projectiles use server-matching padded box collision.
- **Checks:** `./scripts/check.sh` 11/11 PASS on the task branch, `main`, and during the 0.37.2 release; client 133/133 tests, server 164 unit tests plus all integration suites, playtest helpers 20/20 PASS. Headless Chromium verified 3.1007 m sampled jump apex, authoritative horizontal shooter-velocity inheritance `(7.181083, 0, -30.52158)`, cosmetic projectile removal at cover, and no console errors. Production smoke at 0.37.2 confirms secure WebSocket connectivity, protocol 4, two players, and no console errors.

### FIX-021 — Nailgun World-Space Trajectory

- **Status:** ✅ Integrated into `main` at merge commit `26f75c2` (branch commit `97e2810`); released and deployed as **0.37.3** at release commit `da6b4fe`.
- **Task spec:** `docs/tasks/FIX-021.md`
- **Worktree:** `/home/aiagent/slugger-bugs3` (branch `work/fix-021-nailgun-world-trajectory`, base `106e5dd`)
- **Goal:** Launch nailgun projectiles on the fire-time world-space eye/aim ray without adding shooter velocity, so they do not track a moving player.
- **Key changes:** Removed server and client projectile shooter-velocity inheritance. Gravity 44 m/s², 3.2 m apex, and cosmetic cover collision are unchanged.
- **Checks:** `./scripts/check.sh` 11/11 PASS on the task branch, `main`, and the final 0.37.3 release tree; client 132/132, server 164 unit plus all integration suites, playtest helpers 20/20. Local Chromium verified a 7.2 m/s strafing player produces authoritative projectile velocity `(0, 0, -30)` with no lateral tracking and no console errors. Production smoke on 0.37.3 confirms secure WebSocket connectivity, protocol 4, two players, a 6.4 m/s strafing shooter producing the same world-space velocity, and no console errors.

### FIX-022 — Generic Firing-Time Snapshot and Trajectory Independence

- **Status:** ✅ Integrated into `main` at merge commit `87d0235` (branch commit `ae5efc0`); released and deployed as **0.37.4** at release commit `f24ed05`.
- **Task spec:** `docs/tasks/FIX-022.md`
- **Worktree:** `/home/aiagent/slugger-weapons` (branch `work/fix-022-firing-snapshot`, base `a9f195e`)
- **Goal:** Establish a weapon-independent firing-time snapshot and prove nailgun/railgun trajectories cannot be altered by shooter movement after firing; centralize client tuning config.
- **Key changes:** Added server `FiringSnapshot` and client `captureFiringSnapshot`; projectile spawn and railgun hitscan now consume captured world-space origin/direction. Added `client/src/config.ts` for mouse/camera/weapon presentation tuning.
- **Checks:** `./scripts/check.sh` 11/11 PASS on the task branch, `main`, and the final 0.37.4 release tree; client 138/138, server 169 unit plus all integration suites, playtest helpers 20/20. Chromium verified nailgun world-space speed 30 m/s while moving, railgun trace matching the original fire command after post-shot camera/movement, and no console errors. Production smoke on 0.37.4 confirms secure WebSocket connectivity, protocol 4, two players, 7.2 m/s strafing with world-space `(0, 0, -30)` spawn velocity, railgun trace stability after camera movement, and no console errors.
