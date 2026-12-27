# CAMERA-001 — Client Camera and Controls for Walking/Jumping

## Goal

Adapt the client camera and input handling for the new walking/jumping movement model. The camera follows the character smoothly during walking and very high jumps (36m apex), SPACE triggers jump instead of fire, and left mouse button fires weapons. SPACE also wakes from sleeping without immediately jumping after respawn.

## Context

Binding contracts: `client/src/game/contract.ts` (CameraState, CameraController, InputState, MovementKeys, RenderPlayer, SampledPlayer), `client/src/renderer/camera.ts`, `client/src/main.ts`, `client/src/network/combat.ts`, `client/src/combat/audio.ts`, `docs/ARCHITECTURE.md`, `docs/RENDERER.md`, ADR-0001 (renderer-regl), ADR-0002 (server-authoritative).

Current state (from code inspection):
- Camera at fixed distance (CAMERA_DISTANCE = 8) behind/above player, blends with exponential smoothing
- Camera clamped to arena bounds (halfExtent - 0.5, height - 0.5)
- SPACE bound to fire in `main.ts` (`Space: 'fire'`)
- No mouse button fire handler
- Camera update uses `deltaSeconds` from render frame (not simulation tick)

Phase 3 requirements:
- Camera follows character during walking and 36m high jump
- Camera readable during apex and descent
- No clipping into arena geometry
- No excessive camera movement during landing
- SPACE = jump (active) / wake (sleeping)
- Left mouse button = fire
- Same SPACE press that wakes must not immediately trigger jump after respawn

## Scope

- Modify `client/src/main.ts`: SPACE → jump/wake, left mouse → fire
- Modify `client/src/renderer/camera.ts`: camera follows high jumps, clamping for tall arena
- Add jump/wake input to client input handling
- Wake input consumption (prevent immediate jump after respawn)
- Camera smoothing appropriate for fast vertical movement
- Unit tests for camera behavior
- Browser tests: Chromium and Firefox

## Non-goals

- Cinematic camera modes
- Camera shake or complex effects
- Client-authoritative camera position affecting gameplay
- First-person vs third-person toggle

## Owner

TypeScript client agent (camera and controls)

## Base commit

`main` commit `4e6a098`

## Worktree / branch

`/home/aiagent/slugger-camera` / `work/client-004-camera`

## Dependencies

- `main` at `4e6a098`
- MOVEMENT-001 (defines grounded/airborne states, jump semantics — camera reads from snapshots but doesn't own movement logic)
- CLIENT-002 (existing combat UI/audio infrastructure)
- No dependency on CHARACTER-001 (camera works with current sphere renderer)

## Owned files

Client:
- `client/src/main.ts` (input handling: SPACE→jump/wake, mouse→fire)
- `client/src/renderer/camera.ts` (camera follows character during jump)
- `client/src/game/contract.ts` (if InputState/MovementKeys need jump field)
- `client/src/network/combat.ts` (if jump command needs network encoding)
- `client/src/combat/audio.ts` (if jump/landing sounds needed)

Do not edit:
- `server/` (server movement owned by MOVEMENT-001)
- `client/src/renderer/gameRenderer.ts` (renderer owned by VISUAL-001)
- `client/src/combat/ui.ts`, `hud.ts` (combat UI owned by CLIENT-002)

## Interfaces and assumptions

- `InputState` may gain `jump: bool` field OR jump handled via separate input command
- Camera reads `SampledPlayer` position/velocity from interpolated snapshots
- Camera knows player lifecycle state (active/sleeping) to adjust behavior
- SPACE press during ACTIVE + grounded → jump intent sent to server
- SPACE press during SLEEPING → wake intent sent to server
- Wake input consumed: after wake/respawn, SPACE does not immediately trigger jump
- Left mouse click → fire command (weapon selection already via 1/2 keys)
- Camera position clamped to arena bounds (updated for taller arena)
- Camera follows player vertically during 36m jump without clipping

## Acceptance criteria

- [ ] SPACE triggers jump when player is active and grounded
- [ ] SPACE triggers wake when player is sleeping
- [ ] Left mouse button fires selected weapon
- [ ] Holding SPACE does not cause repeated jumps
- [ ] Wake SPACE does not immediately trigger jump after respawn
- [ ] Camera follows character during walking
- [ ] Camera follows character during 36m jump (apex and descent)
- [ ] Camera does not clip into arena geometry
- [ ] Camera movement during landing is not excessive
- [ ] Camera works in Chromium and Firefox
- [ ] Mouse-look aiming preserved
- [ ] Aim direction matches camera yaw/pitch

## Testing requirements (mandatory)

**Functionality to test:** camera follow during jump, SPACE jump/wake distinction, mouse fire, wake input consumption, camera clamping

**Test levels:**
- Unit tests: camera position calculation, input mapping, wake/jump distinction
- Integration tests: main.ts input handling with camera
- Browser tests: Chromium and Firefox - camera during high jump, mouse fire, SPACE jump

**Edge cases and failure conditions:**
- Jump at arena edge (camera clamping)
- Jump to apex (camera follows vertically)
- Landing (camera settles without oscillation)
- Wake from sleeping (camera follows stationary player)
- Rapid SPACE presses (only one jump per grounded period)
- Mouse click during jump (fire while airborne)

**Exact commands to execute:**
- `npm --prefix client run test` (client tests)
- `npm --prefix client run typecheck`
- `npm --prefix client run format:check`
- `npm --prefix client run lint`
- `npm --prefix client run build`
- `./scripts/check.sh` (full validation)

**Required regression tests:**
- All existing client tests continue to pass
- All existing CLIENT-002 combat UI tests continue to pass
- All existing camera tests continue to pass

**Manual verification:** Two real browser clients - walking, jumping, camera follow, mouse fire

## Documentation requirements (mandatory)

**Testing documentation:** No new `docs/TESTING.md` commands required

**Other documentation:**
- `docs/ARCHITECTURE.md` — camera behavior during high jumps
- `docs/RENDERER.md` — camera controller updates

**New fixtures/scripts/CI checks:** No new CI checks required

## Expected completion report

Use the format in `docs/AGENT_WORKFLOW.md`. The report MUST include:
- Task ID and summary
- Files modified
- Branch, worktree, base commit, final commit
- Tests added/changed
- Exact commands executed and actual results
- Untested behavior and why it remains untested
- Documentation updated
- Known limitations and remaining blockers
- Clear status: implemented/compiled/unit-tested/integration-tested/browser-verified/performance-tested/production-verified as applicable