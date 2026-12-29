# VISUAL-005 — Eye Contact, Clean Head and Larger Scoreboard

## Goal

Remove the black visor block and correctly place the eyes, synchronize player facing so two players aiming at each other make eye contact, and enlarge the in-game scoreboard.

## Context

The visor rendered as a large black rectangle and the eyes were difficult to see. Facing was derived from movement velocity, so stationary players did not look where they aimed. The 300 px scoreboard was too small.

## Scope

- Remove the visor box and place eyes clearly on the face.
- Sync camera yaw through the input protocol; server stores cosmetic facing per player and includes it in snapshots.
- Renderer uses synchronized aim yaw for head/model facing, with movement-based fallback for old state.
- Practice bot turns to face the nearest human.
- Enlarge the in-game scoreboard and improve text legibility.
- Update protocol version to 4 and relevant docs/tests.

## Non-goals

- Vertical head/pitch synchronization.
- Changing hitboxes, damage, movement physics or gameplay outcomes.
- Skeletal animation.

## Owner

Lead / integration.

## Base commit

`5b497e6`. Branch commit `5107f65`; integrated at merge commit `1aa90f2`; released as 0.33.0 at `2e2ef7b`.

## Worktree / branch

`/home/aiagent/slugger-eyes` / `work/visual-005-eye-contact`.

## Dependencies

- VISUAL-004 model/scoreboard (integrated base).

## Owned files

- `server/src/game_contract.rs`
- `server/src/protocol.rs`
- `server/src/network/world.rs`
- `server/tests/network_jump.rs`
- `client/src/game/contract.ts`
- `client/src/network/protocol.ts`
- `client/src/network/index.ts`
- `client/src/main.ts`
- `client/src/globals.d.ts`
- `client/src/renderer/humanoid.ts`
- `client/src/renderer/humanoid.test.ts`
- `client/src/renderer/scoreboard.ts`
- `client/src/renderer/geometry.test.ts`
- `client/src/network/snapshotInterpolator.ts`
- `client/src/network/snapshotInterpolator.test.ts`
- `shared/protocol/PHASE1.md`
- `scripts/release.sh`
- `docs/RENDERER.md`, `docs/NETWORK_PROTOCOL.md`, `docs/TESTING.md`, `docs/PROJECT_STATUS.md`
- this task file

## Interfaces and assumptions

- `InputMessage.aimYaw` is a finite camera-yaw value in radians; protocol version becomes 4.
- `PlayerSnapshot.aimYaw` is cosmetic and never used for hit detection.
- Renderer converts camera yaw to model yaw (`-aimYaw`) because camera forward is +X at yaw π/2 while the model's local forward is -Z.
- Old snapshots without `aimYaw` fall back to movement-direction facing.

## Acceptance criteria

- [x] Visor box is gone; eyes are visible on the front of the head.
- [x] Two stationary players aiming at each other have models facing eye-to-eye.
- [x] Bot faces the nearest player.
- [x] Scoreboard is substantially larger and readable.
- [x] Client/server protocol tests and three-player join tests pass.
- [x] `./scripts/check.sh` passes.
- [x] Browser verification shows eye contact, no visor rectangle, and a larger scoreboard with no console errors.

## Testing requirements

- **Functionality to test:** protocol yaw encode/decode, server facing storage/snapshot, renderer yaw conversion, bot facing, eye placement, scoreboard sizing.
- **Test levels:** Rust unit/integration tests, Vitest unit tests, Playwright two-client browser verification.
- **Edge cases:** non-finite yaw, old snapshots without yaw, stationary players, bot nearest-target selection.
- **Exact commands:** `cargo test --manifest-path server/Cargo.toml`, `npm --prefix client run test`, `./scripts/check.sh`.
- **Required regressions:** BOT-001/002, FIX-014 three-player join, existing combat tests.
- **Manual verification:** two browsers face each other, confirm eye contact; inspect scoreboard size and head appearance.

## Documentation requirements

- Update `shared/protocol/PHASE1.md` and `docs/NETWORK_PROTOCOL.md` for protocol v4 and `aimYaw`.
- Update `docs/RENDERER.md` and `docs/TESTING.md`.
- Update `docs/PROJECT_STATUS.md`.

## Expected completion report

Use `docs/AGENT_WORKFLOW.md` format with branch/worktree/base/final commits, exact commands/results and limitations.