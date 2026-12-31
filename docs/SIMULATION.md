# Simulation Contract

## Authority and timing

- The server is authoritative for movement, collisions, weapons, health, pickups, and match outcomes (ADR-0002).
- Server simulation runs at a fixed **120 Hz** baseline (`dt = 1/120 s`, ~8.333 ms), per ADR-0006.
- The fixed timestep is the only physics timestep. Variable frame time, render delta, and network receive timing must never advance gameplay physics.
- Simulation tick is a monotonic integer incremented once per fixed simulation step.

## Initial timing configuration

| Parameter | Initial value | Status |
| --- | ---: | --- |
| Server simulation | 120 Hz | Agreed baseline (configurable constant) |
| Physics timestep | 8.333 ms | Derived from 120 Hz |
| Network snapshots | 30 Hz | Tunable, independent |
| Client input transmission | 60 Hz | Tunable, independent |
| Client rendering | Independent (60+ FPS target) | Browser/display-driven |
| Interpolation buffer | 100 ms | Tunable initial target |
| Max catch-up steps | 8 | Tunable initial bound |

## Fixed-step loop requirements

- Use an accumulator fixed-step loop.
- For each frame/wake: accumulate elapsed real time; while accumulator >= dt and catch-up steps < max, run one simulation tick and subtract dt.
- Bound catch-up to `max_catch_up_steps` (initial 8).
- If work exceeds the catch-up bound, process only the bounded number of steps and record/report an overrun (counter/metric/log). Do not silently drop time without reporting, and do not use a large variable dt to "catch up".
- Keep simulation deterministic for identical input sequences and initial state (within documented floating-point constraints).

## Movement and collision

- Movement is server-authoritative at 120 Hz. Players walk on the arena floor
  using WASD and jump with Mouse 2 (one jump per press, only when grounded).
  Space wakes/respawns sleeping or dead players; it does not jump while active.
- `PlayerState` tracks `grounded` (contact with the arena floor) and
  `jump_ready` (whether a jump may be performed). Both are server-owned;
  clients never decide grounded/airborne state.
- Jump input is a discrete boolean in `InputCommand` (Mouse 2 press). A jump
  is performed when the player is `grounded && jump_ready`; `jump_ready` is
  cleared on jump and re-armed when the client sends `jump=false` (release).
  The client latches a press until the next animation frame, so quick clicks
  between frames are not lost while walking or standing.
- Players who die transition to `Sleeping` and auto-respawn after
  `SLEEPING_MAX_MS` (5 seconds). Space can request an early wake/respawn while
  sleeping or dead.
- Floor contact snaps the player to the floor, kills downward velocity, and
  sets `grounded = true` (no bounce). Ceiling contact kills upward velocity
  (no bounce). Walls reflect with `wall_restitution`.
- Active players are separated by deterministic horizontal player-player
  collision using twice the player radius; sleeping/dead players are excluded.
  A final arena pass keeps corrected positions inside the arena.
- Ground friction decelerates horizontal velocity toward zero when grounded
  with no input, allowing players to stop completely. Air control scales
  steering acceleration while airborne.
- Gravity is 44 m/s²; jump velocity is derived from the 3.2 m apex so the
  lower gravity does not change the apex height.
- Nailgun projectiles use world-space velocity along the fire-time eye/aim ray.
  Shooter velocity is not added, so moving while firing cannot make a
  projectile follow the player model.
- Every weapon captures an immutable firing-time snapshot (world-space origin
  and normalized direction). Projectile and hitscan weapons both consume this
  generic snapshot; after capture, shooter translation, velocity, rotation,
  and camera movement cannot modify the shot.
- Server projectile integration reads only the projectile's own copied state.
  Player state is consulted for collision/hit tests, never to advance the
  projectile.

## Boundaries

- Simulation module has no rendering, DOM, WebGL, or transport dependencies.
- Inputs are explicit data (player input commands / fire commands / spawn decisions), not socket/browser events.
- Networking reads simulation state/snapshots; it does not own movement/collision rules.
- Rendering interpolates/presents authoritative state; it does not own gameplay outcomes.

## Testing expectations

Required automated coverage (when implementing simulation):
- Fixed timestep constant/derivation (120 Hz -> 8.333... ms).
- Monotonic tick progression.
- Deterministic updates for identical input sequences.
- Catch-up processes at most `max_catch_up_steps`.
- Overrun detection/reporting when accumulator exceeds bound.
- No dependence on render frame rate / variable frame delta.

See `docs/TESTING.md`.
