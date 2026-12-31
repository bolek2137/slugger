# Testing Policy and Procedures

This is the canonical testing reference for SLUGGER. It describes the actual state of the repository. See also `docs/PROJECT_STATUS.md` (execution ledger) and `docs/tasks/TEMPLATE.md` (task testing requirements). Any task that introduces or changes a testing procedure, test command, fixture convention, browser verification process, or CI check MUST update this document in the same task.

## Testing philosophy

- Testing is part of implementation, not a separate cleanup phase.
- Every future task that introduces, modifies or fixes functionality MUST include appropriate tests for that functionality.
- A task is not complete merely because code compiles or code was written.
- Never claim a test passed unless it was actually executed. Report exact commands and actual results.
- Prefer small, deterministic, meaningful tests. Do not create meaningless tests to satisfy a metric.
- Do not weaken, skip, or delete tests to obtain a green build. A failing required check blocks integration/release; fix the cause.

## Prerequisites

Verified toolchain (bootstrap environment):

- Node.js `v22.23.5` (CI uses Node 22)
- npm `10.9.9`
- Rust `cargo 1.100.1` / `rustc 1.100.1`
- `rustfmt 1.11.0-stable`
- `clippy 0.1.100`
- Python 3.12 (`python3`) for version/validation scripts
- Optional for browser smoke test: Playwright Python package + browsers (`chromium`, `firefox`) installed locally

Install client dependencies before running client checks:

```bash
npm --prefix client ci
```

## Test suite structure

```text
client/
  src/**/*.test.ts          # Vitest unit tests (pure logic, version/scene helpers)
  vite.config.test.ts       # Vitest/Vite config contract tests
server/
  src/version.rs            # Rust unit tests (version validation / contract)
  tests/version_cli.rs      # Rust integration test (binary --version contract)
scripts/
  check_version.py          # Version validator (has --self-test)
  check.sh                  # Canonical local/CI validation entry point
  verify_browser.py         # Local Playwright WebGL2 browser smoke test (not CI)
```

Planned (add when the feature exists; do not add speculative frameworks):
- `shared/protocol/` fixtures and schema validation tests.
- Server simulation tests (`server/src/sim/` or `server/tests/`).
- Client/server integration tests (transport/protocol).
- Performance/benchmark harness (frame time, tick health, bandwidth).

## Canonical validation command (run all required checks)

From the repository root, after `npm --prefix client ci`:

```bash
./scripts/check.sh
```

This is the canonical local validation entry point. CI runs the same command. It fails on the first required failure, names the failing stage, and does not silently skip required checks.

Stages executed by `./scripts/check.sh`:
1. Root `VERSION` validation (`python3 scripts/check_version.py --self-test --validate-only`).
2. Client dependency/configuration validation (required config files present; installs `npm ci --ignore-scripts` only if `client/node_modules` is missing).
3. Client formatting check (`npm --prefix client run format:check`).
4. Client lint (`npm --prefix client run lint`).
5. Client unit tests (`npm --prefix client run test`).
6. Client production build (`npm --prefix client run build`).
7. Server formatting check (`cargo fmt --manifest-path server/Cargo.toml -- --check`).
8. Server clippy lint, warnings denied (`cargo clippy --manifest-path server/Cargo.toml --all-targets -- -D warnings`).
9. Server unit/integration tests (`cargo test --manifest-path server/Cargo.toml`).
10. Server production build (`cargo build --manifest-path server/Cargo.toml --release`).
11. Client/server version consistency (`python3 scripts/check_version.py --built`).

## Targeted commands

Version:
```bash
python3 scripts/check_version.py --self-test --validate-only
python3 scripts/check_version.py --built   # after client build + server build
```

Client:
```bash
npm --prefix client run typecheck
npm --prefix client run format
npm --prefix client run format:check
npm --prefix client run lint
npm --prefix client run test
npm --prefix client run build
npm --prefix client run dev      # local dev server (manual)
```

Server:
```bash
cargo fmt --manifest-path server/Cargo.toml -- --check
cargo fmt --manifest-path server/Cargo.toml
cargo clippy --manifest-path server/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path server/Cargo.toml
# Focused railgun trace/recovery regression (two real WebSocket clients):
cargo test --manifest-path server/Cargo.toml --test railgun_network_integration
# Player collision and fire-eligibility regressions:
cargo test --manifest-path server/Cargo.toml --test simulation_collision --test nailgun_cadence
# Immediate railgun fire (no charge delay):
cargo test --manifest-path server/Cargo.toml --test railgun --test railgun_network_integration
# Cover obstacles: movement, hitscan, and projectile blocking:
cargo test --manifest-path server/Cargo.toml --test simulation_collision --test railgun --test projectile_sim
npx --prefix client vitest run client/src/renderer/obstacles.test.ts client/src/renderer/materials.test.ts
cargo build --manifest-path server/Cargo.toml
cargo build --manifest-path server/Cargo.toml --release
cargo run --manifest-path server/Cargo.toml -- --version
cargo run --manifest-path server/Cargo.toml   # starts until SIGINT/SIGTERM
```

### Two-bot combat scenarios (BOT-001)

Headless bots connect to the real in-process WebSocket server. They move, select weapons, and fire while the harness records authoritative snapshots/events and checks combat invariants. No browser is required.

Run all scenarios (about 13 seconds):
```bash
cargo test --manifest-path server/Cargo.toml --test bot_combat -- --nocapture
```

Run one scenario:
```bash
BOT_COMBAT_SCENARIO=railgun_body_hit cargo test --manifest-path server/Cargo.toml --test bot_combat -- --nocapture
BOT_COMBAT_SCENARIO=railgun_headshot cargo test --manifest-path server/Cargo.toml --test bot_combat -- --nocapture
BOT_COMBAT_SCENARIO=railgun_head_miss cargo test --manifest-path server/Cargo.toml --test bot_combat -- --nocapture
BOT_COMBAT_SCENARIO=free_fight cargo test --manifest-path server/Cargo.toml --test bot_combat -- --nocapture
```

Write output to a specific directory and optionally enable server debug logs:
```bash
BOT_COMBAT_OUT=/tmp/opencode/bot-combat BOT_COMBAT_DEBUG=1 \
  cargo test --manifest-path server/Cargo.toml --test bot_combat -- --nocapture
```

Each scenario writes `<scenario>.jsonl` (every server message observed by each bot, tagged with `botId`) and `<scenario>.summary.json` (assertions and aggregate metrics). The free-fight summary includes shots, hits, damage events, deaths, projectile spawns, headshots, and unmatched railgun-hit invariants.

Coverage:
- `railgun_body_hit`: body hit location, 100 damage, death, eye-height origin, and body endpoint.
- `railgun_headshot`: head hit location, 100 damage, and head endpoint.
- `railgun_head_miss`: aim just outside the head/body hitboxes; no hit, damage, or health loss.
- `free_fight`: 6-second two-bot movement/combat run with railgun and nailgun, validating finite positions, projectile spawns, and matching railgun damage events.

### Practice bot target (BOT-003)

The server can spawn a stationary, server-managed target named `BOT`. It uses the normal authoritative player hitboxes, damage, death and 5-second auto-respawn lifecycle; it is not a browser-side fake and does not open a WebSocket session.

Enable it for local runs with `practice_bot = true` in `server.cfg` or `SLUGGER_PRACTICE_BOT=1`. The production `server/server.cfg` enables it; the default remains disabled so existing test servers are unchanged. The bot is present for solo practice and leaves when a second human joins, returning if the server drops back to one human.

Run the real-protocol integration test (bot appears in snapshots and takes nailgun damage):
```bash
cargo test --manifest-path server/Cargo.toml --test practice_bot -- --nocapture
```

For browser verification, build client/server, start the server with the bot enabled, connect a browser client, confirm `BOT` appears in the arena/scoreboard, shoot it with the nailgun and railgun, and verify authoritative damage/death followed by respawn after 5 seconds. Record console errors (must be none).

### Multiplayer capacity and stale-client recovery (FIX-014)

Three human clients can share a server with the practice bot; the regression test connects all three through the real protocol and verifies every client sees all four players:
```bash
cargo test --manifest-path server/Cargo.toml --test multiplayer_capacity -- --nocapture
```

If a browser has a stale client after a release, the server's version-mismatch response triggers one cache-busting reload (preserving `?server=`). A five-minute session cooldown prevents reload loops; if the mismatch persists, the normal error remains visible. Unit coverage is in `client/src/versionReload.test.ts`. For a manual three-player check, open three independent browser clients and confirm all receive unique IDs and see each other plus `BOT`.

## How to add tests

### Unit tests
- **Client (Vitest):** place `*.test.ts` next to the module (e.g. `client/src/foo.test.ts`) or under `client/src/`. Test pure logic, validation, state transitions, and error paths. Run `npm --prefix client run test`.
- **Server (Rust):** place unit tests in `#[cfg(test)] mod tests` inside the module. Place binary/CLI/integration tests in `server/tests/*.rs`. Run `cargo test --manifest-path server/Cargo.toml`.

### Integration / simulation tests
- Add server simulation tests as deterministic fixed-tick Rust tests (no rendering/transport dependency).
- Add protocol/schema tests as fixtures under `shared/` when the protocol is introduced.
- Client/server integration tests must exercise the real message/transport boundary once it exists.

### Timing / simulation / networking tests (Phase 1 required)

Per ADR-0006 (120 Hz fixed server simulation baseline), Phase 1 implementations must include automated tests for:

- Fixed timestep calculation (`120 Hz` -> `1/120 s`, ~8.333 ms).
- Monotonic simulation tick progression.
- Deterministic updates for identical input sequences and initial state.
- Bounded catch-up behavior (`max_catch_up_steps`, initial 8).
- Tick overrun detection/reporting when accumulator exceeds the bound.
- Independence from client rendering frequency / variable frame delta.
- Snapshot-to-simulation-tick association.
- Snapshot scheduling independent of simulation frequency (30 Hz initial target, configurable).
- Snapshot interpolation on the server-tick timeline under irregular arrival timing, including startup, joins/leaves, stale snapshots and bounded late-snapshot extrapolation (FIX-013).
- Windowed FPS measurement and measured-delta cosmetic projectile integration at 30/60/144 Hz (FIX-013).

Benchmarking (Phase 1 integration, record results): measure 60 Hz, 120 Hz, and 128 Hz; compare server CPU usage, average/worst tick execution time, tick overruns, collision consistency, and player-count scaling. Keep 120 Hz as baseline unless measurements show a material technical problem.

### Regression tests
- Every bug fix or behavior change must include a regression test that fails before the fix and passes after it.
- Name the case after the behavior/regression, not after the implementation detail.

### Test fixtures
- Keep fixtures small, deterministic, and versioned with the code that uses them.
- Store shared protocol fixtures under `shared/protocol/` (when created). Store client-only fixtures next to tests or under `client/src/__fixtures__/`; store server-only fixtures under `server/tests/fixtures/`.
- Do not commit generated build output, `node_modules/`, `target/`, secrets, or large binary captures.

## Browser verification

Browser verification confirms real browser behavior. A successful build does not count as browser compatibility.

### Automated local smoke test (Playwright)

After building the client (`npm --prefix client run build`), run:

```bash
python3 scripts/verify_browser.py --report-only
```

The script serves `client/dist` locally and checks Chromium and Firefox:
- page loads and reports `window.__SLUGGER_VERSION__ == root VERSION`;
- no WebGL2 initialization error (or reports the error clearly);
- `#scene` canvas screenshot contains >= 2 distinct colors (non-blank render);
- error UI is visible when WebGL2 is forced unavailable.

`--report-only` prints PASS/FAIL per browser but exits 0 (useful when an environment lacks GPU/WebGL2). Omit `--report-only` to make failures exit non-zero.

### Manual browser verification procedure

Use this when Playwright/browser automation is unavailable or when validating a real desktop browser:

1. Build and serve the client: `npm --prefix client run build && npm --prefix client run preview` (or `npm --prefix client run dev`).
2. Open the printed URL in Chromium and in Firefox.
3. Confirm the page shows `SLUGGER diagnostic scene` and `Version: 0.1.0` (or current root VERSION).
4. Confirm the canvas shows the test scene (a colored triangle on a dark background).
5. Open DevTools console and confirm there are no errors.
6. Confirm WebGL2 failure path: in DevTools, run `HTMLCanvasElement.prototype.getContext = () => null` before reload (or disable WebGL2), reload, and confirm a readable error appears in `#error`.
7. Record browser name/version, OS, command, and observed result.

### Browser input verification (INPUT-001)

Verifies the canonical control scheme (Mouse 1 = fire, Mouse 2 = jump, Space = wake/respawn) in real browsers against a locally running server.

**Prerequisites:** Rust server built (`cargo build --manifest-path server/Cargo.toml`), client built (`npm --prefix client run build`), server running on `127.0.0.1:10003` (or configured port).

**Procedure (Chromium and Firefox, two clients):**

1. Open two browser windows to the client URL.
2. Confirm both players connect and appear in the arena.
3. **Mouse 1 fire:** Left-click on the canvas while active → a fire command is sent; the server responds with `shotResult` (railgun fires immediately when recovery allows, nailgun cadence preserved).
   - **Railgun trace/recovery (FIX-009/FIX-010/FIX-016):** Fire once; both clients must show the same blue trace from the shooter's eye/crosshair line to the authoritative impact/wall endpoint, fading over 1 second. The shot fires immediately on click (no charge). Repeated clicks before 3 seconds must produce no shot/beam and no discharge sound. At or after the 3-second recovery boundary, the next click fires immediately.
4. **Mouse 2 jump:** Right-click on the canvas while active and grounded → player jumps (vertical velocity becomes positive). Holding right-click does not repeat jumps.
5. **Space while alive:** Press Space while active → nothing happens (no jump, no fire).
6. **Space wake after death:** Wait for player to die → press Space → player respawns at a server-selected valid spawn point.
7. **Other players see same result:** Both clients observe the same authoritative jump/respawn events.
8. **Pointer-lock loss:** Lose pointer lock (Esc) and reacquire → controls continue working (no stuck movement/firing).
9. **Focus loss:** Switch tabs/windows → all input state clears (no stuck keys/mouse buttons).
10. **Context menu:** Right-click on the canvas does not open the browser context menu.
11. **Space scroll:** Pressing Space does not scroll the page while the game has focus.

Record browser name/version, OS, and observed result for each check.

### Frame pacing verification (FIX-013)

After building the client and server and connecting two local clients:

1. Read `window.__SLUGGER_GAME__.fps` several times over at least 3 seconds. Values must track the actual animation-frame cadence (allowing for software-rendering limits) and update about twice per second, not jitter every frame.
2. Move one player at full speed while sampling that player's `window.__SLUGGER_GAME__.players` position from both clients each animation frame.
3. In the steady-speed portion, verify there are no repeated-position holds followed by catch-up jumps; per-frame speed should remain close to the server's authoritative 7.2 m/s cap.
4. Fire the nailgun and confirm the cosmetic projectile crosses the arena at the same apparent speed at different display refresh rates. Hits and damage remain server-confirmed.
5. Confirm no console errors. Record browser, GPU/software renderer, resolution and observed frame rate.

Unit coverage lives in `client/src/framePacing.test.ts`, `client/src/renderer/projectileMotion.test.ts` and `client/src/network/snapshotInterpolator.test.ts`. The interpolation tests inject irregular arrival timestamps and verify stable tick-timeline sampling and bounded extrapolation.

### Movement feel, weapon path and cover verification (FIX-019)

- Unit tests: `cd client && npx vitest run src/renderer/camera.test.ts src/game/contract.test.ts src/renderer/humanoid.test.ts src/renderer/materials.test.ts src/renderer/obstacles.test.ts`.
- Server tests: `cargo test --manifest-path server/Cargo.toml --test movement_jump --test movement_landing --test balance_constants --test simulation_collision`.
- Browser: start the local Rust server and Vite preview, connect two Chromium clients with Playwright, acquire pointer lock, and sample `window.__SLUGGER_GAME__` while looking, strafing, jumping and walking.
- Verify a 100-count horizontal mouse event produces about `0.15 rad` of yaw, D/A move along the camera-right axis at about 7.2 m/s, and a right-click jump reaches the tuned 3.2 m apex (about 3.12 m when sampled from interpolated 30 Hz snapshots) with a roughly 0.76 s arc.
- Verify a quick Mouse 2 press/release between frames still jumps, including while walking.
- Inspect screenshots of all three cover blocks from more than one angle: they must be 2.7 m tall, dark green, visibly outlined, and free of console errors. Jump onto each box and confirm the server-authoritative landing position on top.
- Fire both weapons along the same eye/aim line at cover edges; neither weapon may use a different muzzle-offset path or clip through/over cover. Railgun feedback must appear immediately for the local shooter while hits remain server-confirmed.
- Strafe while firing the nailgun: authoritative and cosmetic projectile velocity must remain world-space along the fire-time eye/aim ray. A moving shooter must not impart lateral velocity that makes the projectile follow the player model. Cosmetic projectiles must stop at cover rather than pass through it.

### Firing-time snapshot verification (FIX-022)

- Server unit/simulation tests: `cargo test --manifest-path server/Cargo.toml --lib`.
  - `projectile_trajectory_ignores_all_shooter_motion_axes` compares moving and stationary-shooter projectiles over right, left, forward, backward, forward+right, forward+left, and jump cases.
  - `fired_nailgun_trajectory_is_independent_of_later_input_and_rotation` exercises the actual `Simulation::fire_nailgun` path and changes movement/aim input after firing.
  - `firing_snapshot_fixes_railgun_origin_and_direction` resolves a real hitscan hit before moving/rotating the shooter and confirms the original result is unchanged.
- Client tests: `npm --prefix client run test -- --run src/game/firing.test.ts src/config.test.ts src/renderer/projectileMotion.test.ts src/renderer/camera.test.ts`.
  - Capture a camera snapshot, then mutate camera position/yaw/pitch; origin, direction, velocity, and hitscan point stay fixed.
  - Verify config-backed mouse sensitivity, projectile collision radius, and beam duration.
- Integration suites: `cargo test --manifest-path server/Cargo.toml --test projectile_sim --test projectile_swept_collision --test railgun --test railgun_network_integration --test nailgun_network_integration`.
- Browser: start the local server and built client, then verify (a) fire nailgun and strafe/move/rotate camera, (b) fire railgun and move/turn camera. The shot must keep its fire-time world trajectory, server projectile spawn velocity must not contain shooter movement, and no console/page errors may appear.
- Inspect the railgun path separately from the nailgun: `network/world.rs` must capture the firing snapshot before `fire_with_snapshot`; `railgun.rs` must trace using only that snapshot's origin/direction.

### Audio verification (AUDIO-002)

- Unit tests: `npx vitest run client/src/combat/audio.test.ts`.
- The suite verifies every cue, filter/compressor setup, headshot low impact and C-major chime, moderate levels, rapid headshots, and destroyed/suspended context behavior.
- Browser: unlock audio with a click, fire both weapons, take damage, collect a pickup, die/respawn, and confirm a server-confirmed headshot plays the distinct reward chime. Confirm no console errors.

### Humanoid and in-game scoreboard verification (VISUAL-004)

- Unit tests: `npx vitest run client/src/renderer/humanoid.test.ts client/src/renderer/scoreboard.test.ts`.
- Browser: connect two clients, confirm eyes/neck are visible and no visor block is present, boots touch the floor, legs animate while walking and settle at idle, and the scoreboard appears in the top-right of the rendered game frame with names/scores and local highlighting.
- The scoreboard stays 300 px wide with larger title/subtitle/row fonts.
- Face the two clients at each other with their crosshairs and confirm the models make eye contact, including while stationary.
- Confirm there is no `#scoreboard` HTML element and no console errors.


### Bootstrap browser verification record (2026-12-26)

Environment: Linux (headless), Playwright Python, Chromium 159.0.8154.6, Firefox 159.0, SwiftShader/llvmpipe software rendering flags.

| Check | Chromium 159.0.8154.6 | Firefox 159.0 (Playwright headless) |
| --- | --- | --- |
| Load built client (`client/dist`) | PASS | PASS |
| `window.__SLUGGER_VERSION__ == 0.1.0` | PASS | PASS (version set before render in current bootstrap) |
| WebGL2 + regl test scene rendered (canvas non-blank) | PASS (31230 distinct colors) | PASS |
| Graceful WebGL2-unavailable error UI (`#error` visible, `window.__SLUGGER_WEBGL2_ERROR__` set) | PASS (forced getContext=null) | PASS (natural failure path) |
| Console errors | No blocking errors observed | No blocking errors observed |

Known limitation: None — Firefox WebGL2 positive rendering has been verified in both headless and desktop environments.

## Playtest (Phase 3)

The playtest harness (`scripts/playtest.py`) drives two real browser clients
(Chromium via Playwright) against a locally-running Rust server and collects
movement and combat measurements. It does **not** modify server or client
source — it measures through the public WebSocket protocol and the client's
exposed debug state (`window.__SLUGGER_GAME__`).

### Prerequisites

- Python 3.12 (`python3`)
- Playwright Python package with Chromium browser installed:

```bash
pip install playwright
playwright install chromium
```

- The Rust server binary (built automatically by the harness if missing)
- The Vite client built (built automatically by the harness if missing)

### Playtest commands

Movement scenario (walking speed, acceleration, stopping, jump apex):

```bash
python3 scripts/playtest.py --scenario movement --duration 60
```

Combat scenario (railgun/nailgun hit rates, headshots, lifespan, sleeping):

```bash
python3 scripts/playtest.py --scenario combat --duration 120
```

### What the playtest measures

| Metric | Source | Expected |
|--------|--------|----------|
| Average walking speed | Snapshot position deltas | ≈ 7.2 m/s (max walk speed) |
| Acceleration time | Time to reach ~5 m/s | ≈ 0.15 s to 7.2 m/s with 48 m/s² steering |
| Stopping time | Time to near-stop after release | ≈ 0.15 s from 7.2 m/s with 48 m/s² ground friction |
| Jump apex | Max Y position during jump | ≈ 3.95 m (3.2 m above floor + 0.75 m radius) |
| Jump duration | Airborne-to-landing time | ≈ 0.76 s (about 0.38 s up + 0.38 s down) |
| Grounded/airborne ratio | Snapshot `grounded` flag | Varies by scenario |
| Railgun hit rate | `shotResult` events with hit=true | Scenario-dependent |
| Railgun headshot % | `damageEvent` with hitLocation=head, damage=100 | Scenario-dependent |
| Nailgun hit rate | `damageEvent` with damage 5 or 30 | Scenario-dependent |
| Average player lifespan | First-to-last `deathEvent` gap | Scenario-dependent |
| Average sleeping duration | Death-to-respawn tick gap | Scenario-dependent |
| Health pickups per player | `pickupEvent` collectedBy | Scenario-dependent |
| Tick overruns | Server log "simulation overrun" lines | 0 under normal load |

### Unit tests

The harness includes pure measurement helpers covered by unit tests:

```bash
python3 scripts/playtest_test.py
# or
python3 -m unittest discover -s scripts -p 'playtest_test.py'
```

These test distance/speed helpers, jump metrics, hit-rate/overrun counting,
snapshot parsing, and lifespan/sleeping helpers without starting a server or
browser.

### Results

Results are written to `playtest_results.json` in the repository root and
printed to stdout. The harness exits 0 if all measured metrics are within
expected ranges, non-zero otherwise.

### Known limitations

- Playwright/Chromium must be installed; headless mode requires a working
  software/OpenGL renderer (use `--use-gl=angle --use-angle=swiftshader` flags
  on headless Linux).
- The combat scenario's hit rate depends on player aim and positioning; zero
  hits is a valid measurement (players were not on target), not a harness
  failure.
- `grounded`/`lifecycle` are read from raw WebSocket snapshot messages, not
  from `window.__SLUGGER_GAME__` (which exposes only position/velocity).
- The harness does not enforce a hard scenario duration; `--duration` is
  recorded for reporting but the scripted phases run to completion.


GitHub Actions workflow: `.github/workflows/ci.yml`.

CI installs Node 22 and Rust (`rustfmt`, `clippy`), runs `npm --prefix client ci`, then runs the canonical `./scripts/check.sh`. CI fails on any required failure.

Browser Playwright rendering is **not** a CI gate in this bootstrap because reliable headless WebGL2 support is environment-dependent here; browser verification is documented above as a local/manual procedure. When a stable browser WebGL2 CI environment is available, add it to CI and update this document.

## Diagnosing failures

- **Version failure:** confirm root `VERSION` contains a single `MAJOR.MINOR.PATCH` value and that client/server derive it (no hardcoded copies).
- **Client format/lint/type errors:** run the targeted command, then `npm --prefix client run format` for formatting fixes; do not disable rules to hide issues.
- **Client test failure:** run `npm --prefix client run test -- --reporter=verbose` and inspect the failing assertion.
- **Server fmt/clippy failure:** run `cargo fmt --manifest-path server/Cargo.toml` then re-run clippy; fix warnings instead of allowing them.
- **Version parity failure:** rebuild client/server and ensure both read root `VERSION`.
- **Browser smoke failure:** run `python3 scripts/verify_browser.py --report-only`, open the built `client/dist` manually, and check DevTools console/WebGL settings.

## Reporting test results

Every task handover must include:
- Tests added or modified.
- Exact commands executed.
- Actual results (pass/fail and relevant counts/output summary).
- Untested behavior and why it remains untested.
- Documentation updated.
- Known regression risks.

## Known gaps (bootstrap)

- No gameplay/simulation/physics/combat/network protocol tests yet (features not implemented).
- No client/server integration transport tests yet (transport intentionally not selected).
- No automated performance/frame-time/tick-health benchmarks yet.
- Positive Firefox WebGL2 rendering is verified in both headless and desktop environments.
- Browser smoke test is local/manual, not a CI gate.
