# ADR-0014: Movement Redesign — Walking and Jumping Replaces Bouncing

- Status: Accepted
- Date: 2026-12-27
- Related: ADR-0002 (server authority), ADR-0006 (fixed 120 Hz tick)

## Context

SLUGGER's original movement model used continuous bouncing: players were spheres
with perfect restitution (`floor_restitution = 1.0`, `wall_restitution = 1.0`)
that never stopped, and a `min_horizontal_speed = 2.0` prevented voluntary
stopping. This does not match conventional FPS gameplay. The arena ceiling
(height 10 m) was also too low for a meaningful jump.

Phase 3 gameplay requires conventional walking and manual jumping: players walk
on the arena floor with WASD, jump with Mouse 2 (right button), land cleanly
without automatic bouncing, and can stop completely. Space wakes/respawns
sleeping or dead players; it does not jump while active.

## Decision

Replace continuous bouncing physics with walking and jumping physics:

- **Walking**: WASD applies world-space steering acceleration on the ground.
  Ground friction decelerates toward zero when no input is held, so players can
  stop completely (no minimum speed). Horizontal speed clamps to
  `max_walk_speed`.
- **Jumping**: Mouse 2 performs a single jump when `grounded && jump_ready`.
  `jump_ready` is cleared on jump and re-armed when the client sends
  `jump=false` (release). Holding Mouse 2 does not repeat jumps.
- **Jump height**: apex reaches 20 × character standing height. With
  `H_character = 1.8 m`, `H_jump = 36 m`, `gravity = 18 m/s²`,
  `jump_velocity = sqrt(2 × 18 × 36) = 36 m/s`. Time to apex: 2 s = 240 ticks
  at 120 Hz.
- **Collision**: floor contact stops downward motion and sets `grounded = true`
  (no bounce). Ceiling contact stops upward motion (no bounce). Walls reflect
  with `wall_restitution` (configurable, default 0.3).
- **Air control**: steering acceleration while airborne is scaled by
  `air_control` (configurable, default 0.4).
- **Configurable tuning**: `jump_velocity`, `air_control`, `ground_friction`,
  `max_walk_speed`, `steering_acceleration`, `wall_restitution`,
  `floor_restitution` are all fields on `MovementConfig`.
- **Arena height**: increased from 10 m to 45 m to accommodate the 36 m jump
  plus character height and margin. Horizontal dimensions unchanged.
- **120 Hz fixed timestep preserved** (ADR-0006 unchanged).
- **Server-authoritative**: `grounded` and `jump_ready` are computed by the
  server; clients never decide movement state.

## Types changed

- `PlayerState`: adds `grounded: bool` and `jump_ready: bool`.
- `InputCommand`: adds `jump: bool` (discrete jump intent).
- `MovementConfig`: adds `jump_velocity`, `air_control`, `ground_friction`,
  `max_walk_speed`; `min_horizontal_speed` and `max_horizontal_speed` removed
  (players can stop; speed clamped by `max_walk_speed`).
- `ARENA_HEIGHT`: 10.0 → 45.0.

## Tuning defaults

| Parameter | Value |
| --- | --- |
| gravity | 18.0 m/s² |
| steering_acceleration | 40.0 m/s² |
| jump_velocity | 36.0 m/s |
| air_control | 0.4 |
| ground_friction | 40.0 m/s² |
| max_walk_speed | 6.0 m/s |
| wall_restitution | 0.3 |
| floor_restitution | 0.0 |
| arena_height | 45.0 m |

*FIX-011 (2026-12-29): steering acceleration and ground friction were raised from 12/10 to 40/40 m/s² to reduce the time to reach walking speed and stop to about 0.15 s at 120 Hz. Max walking speed remains 6 m/s.*

*FIX-018 (2026-12-30): jump tuning was revised for responsive FPS movement. The 36 m apex, gravity of 18 m/s² and 36 m/s jump velocity above are historical; current values are a 2.8 m apex, gravity 55 m/s² and jump velocity 17.549929 m/s (about 0.319 s to apex and 0.64 s total airtime). The 45 m arena height and all other decisions in this ADR remain unchanged.*

*FIX-019 (2026-12-30): movement and cover were retuned after playtesting. The current jump apex is 3.2 m with gravity 55 m/s² and jump velocity 18.761663 m/s. Cover is 2.7 m tall so a 2.8 m jump clears it; the extra jump margin makes mounting reliable. Maximum walk speed is 7.2 m/s with 48 m/s² steering and ground friction (20% faster than 6 m/s / 40 m/s²). All weapons share the eye-origin/aim ray with no muzzle offset.*

*FIX-020 (2026-12-30): gravity is reduced 20% from 55 to 44 m/s²; jump velocity is retuned to 16.780942 m/s to preserve the 3.2 m apex. Nailgun projectiles inherit the shooter's horizontal velocity so strafing does not pull shots off the crosshair. Cosmetic nailgun projectiles now stop at cover using the server's padded box-segment semantics.*

*FIX-021 (2026-12-30): the FIX-020 projectile-velocity inheritance is superseded. Nailgun projectiles now use world-space velocity along the fire-time eye/aim ray; shooter velocity is not added, so a projectile fired while strafing does not follow the moving player model. The 44 m/s² gravity, 3.2 m apex, and cosmetic cover collision remain unchanged.*

## Consequences

- SIMULATION-001 movement tests must be rewritten for the walk/jump model;
  bounce-based tests (floor/ceiling restitution, min speed) are replaced.
- `docs/GAME_RULES.md` movement section updated to walking/jumping.
- `docs/SIMULATION.md` documents grounded/airborne state and jump input.
- Client input mapping (Mouse 2 → jump, Space → wake/respawn) is owned by
  client tasks (INPUT-001) and documented here.
