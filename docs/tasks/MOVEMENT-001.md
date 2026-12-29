# MOVEMENT-001 — Server Movement Redesign: Walking and Jumping

## Goal

Replace the continuous bouncing movement with conventional walking and manual jumping. Players walk on the arena floor using WASD, jump with SPACE, and land cleanly without automatic bouncing. Jump apex reaches 20× the character's standing height. All movement remains server-authoritative at 120 Hz.

## Context

Binding contracts: `server/src/game_contract.rs` (MovementConfig, PlayerState, InputCommand, ArenaConfig), `server/src/sim/motion.rs`, `server/src/sim/collision.rs`, `server/src/sim/mod.rs`, `docs/GAME_RULES.md`, `docs/ARCHITECTURE.md`, `docs/SIMULATION.md`, ADR-0002 (server-authoritative), ADR-0006 (fixed 120 Hz tick).

Current state (from code inspection):
- Players are spheres with `player_radius: 0.75`, `floor_restitution: 1.0`, `wall_restitution: 1.0` — perfect bounce, never stop
- `min_horizontal_speed: 2.0` — players always retain minimum speed, cannot stop
- `gravity: 18.0`, `steering_acceleration: 5.0`, `max_horizontal_speed: 7.0`
- Arena: `half_extent: 24`, `height: 10` — ceiling too low for 20× jump
- SPACE is currently bound to fire in `client/src/main.ts`

Phase 3 gameplay requirements (definitive):
- Players walk normally; no automatic bouncing
- SPACE triggers one jump per press; holding SPACE does not repeat
- Jump apex = 20 × character standing height
- Grounded/airborne state tracking
- Landing stops downward motion cleanly (no bounce)
- Ceiling collision stops upward movement
- Wall collision reflects or stops (configurable)
- Knockback must work with new movement model
- Movement speed, acceleration, air control, friction all configurable
- 120 Hz fixed server timestep preserved

## Scope

- Replace bouncing physics with walking physics in `server/src/sim/motion.rs`
- Update `server/src/sim/collision.rs` for floor/ceiling/wall contact without bounce
- Add grounded/airborne state and jump eligibility to `PlayerState`
- Add `jump` boolean to `InputCommand`
- Add jump-related tuning values to `MovementConfig` (jump_velocity, air_control, ground_friction, max_walk_speed)
- Increase arena height to accommodate 20× jump height with clearance
- Integrate jump input processing into `Simulation::step()`
- Landing detection (transition airborne → grounded)
- Unit tests for jump height, walking, grounded detection, landing
- Integration tests with Simulation step

## Non-goals

- Client-side movement prediction (server remains authoritative)
- Double jump, air jump, wall jump
- Complex character animation (cosmetic only, VISUAL-001)
- Ragdoll physics
- Multiple movement modes (sprint, crouch, etc.)
- Changing arena horizontal dimensions (only vertical for ceiling clearance)

## Owner

Rust simulation agent (server-side movement and physics)

## Base commit

`main` commit `4e6a098`

## Worktree / branch

`/home/aiagent/slugger-movement` / `work/server-003-movement`

## Dependencies

- `main` at `4e6a098` (all Phase 1 + Phase 2 combat tasks merged)
- No dependency on CHARACTER-001/PROJECTILE-001/AUDIO-001 (server movement is independent)
- `docs/GAME_RULES.md` will be updated by this task to reflect walking/jumping

## Owned files

Server:
- `server/src/game_contract.rs` (MovementConfig, PlayerState, InputCommand, arena height)
- `server/src/sim/motion.rs` (walking, jumping, friction, air control)
- `server/src/sim/collision.rs` (floor/ceiling/wall contact without bounce)
- `server/src/sim/mod.rs` (jump input integration, grounded tracking, landing)
- `server/tests/movement_walk.rs` (new)
- `server/tests/movement_jump.rs` (new)
- `server/tests/movement_landing.rs` (new)
- `docs/GAME_RULES.md` (movement section update)
- `docs/SIMULATION.md` (if movement timing details change)

Do not edit:
- `client/` (client changes owned by CAMERA-001, NETWORK-003)
- `server/src/voice_chat.rs` (voice chat, separate concern)
- `server/src/sim/voice_chat.rs` (voice chat, separate concern)

## Interfaces and assumptions

- `InputCommand` gains `jump: bool` field (discrete jump intent, not an axis)
- `PlayerState` gains `grounded: bool` and `jump_ready: bool` fields
- `MovementConfig` gains: `jump_velocity`, `air_control`, `ground_friction`, `max_walk_speed`
- Arena `height` increased from 10 to 45 (to accommodate 36m jump + character height + margin)
- Character standing height H_character = 1.8m (gameplay tuning value, derived from collision dimensions)
- Jump apex H_jump = 20 × 1.8 = 36m
- With gravity 18 m/s²: v0 = sqrt(2 × 18 × 36) = 36 m/s initial vertical velocity
- Time to apex: 36/18 = 2 seconds = 240 ticks at 120 Hz
- Jump only when grounded && jump_ready
- jump_ready set false on jump, set true on SPACE release (handled client-side via input state)
- Floor contact: position.y = radius, velocity.y = 0, grounded = true
- Ceiling contact: position.y = ceiling, velocity.y = 0 (stop upward, no bounce)
- Wall contact: reflect with wall_restitution (or stop, configurable)
- No min_horizontal_speed (players can stop completely)
- Ground friction decelerates to stop when no input

## Acceptance criteria

- [ ] Players walk normally on arena floor with WASD
- [ ] Players can stop completely (no min speed)
- [ ] SPACE triggers jump only when grounded
- [ ] Holding SPACE does not cause repeated jumps
- [ ] Jump apex reaches 36m (20 × 1.8m character height) within documented tolerance
- [ ] Gravity pulls player back down naturally
- [ ] Landing stops downward motion cleanly (no bounce)
- [ ] Ceiling collision stops upward movement
- [ ] Wall collision works (reflect or stop)
- [ ] Airborne horizontal control is configurable (air_control)
- [ ] Ground friction is configurable (ground_friction)
- [ ] Movement speed is configurable (max_walk_speed)
- [ ] 120 Hz fixed timestep preserved
- [ ] Server-authoritative: client never decides grounded/airborne state
- [ ] Knockback compatible with new movement model
- [ ] Multiple players can walk and jump simultaneously
- [ ] Chromium verification performed

## Testing requirements (mandatory)

**Functionality to test:** walking, jumping, jump height, grounded detection, landing, ceiling collision, wall collision, friction, air control, jump readiness

**Test levels:**
- Unit tests: jump velocity calculation, grounded state transitions, friction application, air control scaling
- Integration tests: Simulation.step() with jump input, multiple players jumping, landing after jump
- Simulation tests: determinism with jump sequences, jump height consistency

**Edge cases and failure conditions:**
- Jump while airborne (rejected)
- Jump while on cooldown (jump_ready false) — rejected
- Ceiling hit during jump (upward velocity stops)
- Wall hit during jump (horizontal movement affected)
- Rapid successive jumps (each requires grounded + jump_ready)
- Landing exactly at apex (edge case)
- Zero input while grounded (friction brings to stop)
- Full diagonal input (normalized, no speed increase)

**Exact commands to execute:**
- `cargo test --manifest-path server/Cargo.toml` (server tests)
- `cargo clippy --manifest-path server/Cargo.toml --all-targets -D warnings`
- `cargo fmt --manifest-path server/Cargo.toml --check`
- `cargo build --release --manifest-path server/Cargo.toml`
- `./scripts/check.sh` (full validation)

**Required regression tests:**
- All existing simulation tests continue to pass
- All existing COMBAT-001 health/damage tests continue to pass
- All existing WEAPON-001 railgun tests continue to pass
- All existing WEAPON-002 nailgun tests continue to pass

**Manual verification:** Two real browser clients - walking, jumping, landing, ceiling clearance

## Documentation requirements (mandatory)

**Testing documentation:** No new `docs/TESTING.md` commands required

**Other documentation:**
- `docs/GAME_RULES.md` — replace bouncing movement section with walking/jumping
- `docs/SIMULATION.md` — document grounded/airborne state, jump input
- `docs/ARCHITECTURE.md` — if movement subsystem description changes
- `docs/ADR-0014` (new ADR) — movement redesign: walking and jumping replaces bouncing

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

## Initial tuning values (documented, subject to playtest adjustment)

| Parameter | Value | Rationale |
|-----------|-------|-----------|
| H_character | 1.8 m | Typical humanoid standing height |
| H_jump | 36 m | 20 × 1.8 m (directive requirement) |
| gravity | 18.0 m/s² | Existing value, retained |
| jump_velocity | 36.0 m/s | sqrt(2 × 18 × 36) = 36 |
| max_walk_speed | 6.0 m/s | Responsive walking (was 7.0 max with bounce) |
| steering_acceleration | 40.0 m/s² | Responsive acceleration (was 5.0, then 12.0; see FIX-011) |
| ground_friction | 40.0 m/s² | Quick stop when no input (was 10.0; see FIX-011) |
| air_control | 0.4 | Reduced but present aerial control |
| wall_restitution | 0.3 | Some wall bounce, not perfect |
| floor_restitution | 0.0 | No bounce on landing |
| arena_height | 45.0 m | 36m jump + 1.8m character + ~7m margin |
| arena_half_extent | 24.0 m | Unchanged |