# Mathematical Model — SLUGGER Simulation

This document defines the canonical mathematical model for SLUGGER's gameplay
simulation. All movement, collision, weapon, and damage behaviour must follow
these equations and conventions. Any deviation requires an ADR.

## Coordinate Convention

- World space is right-handed: **+X right, +Y up, +Z forward**.
- All distances are in **metres**.
- All times are in **seconds**.
- Simulation tick rate is **120 Hz** (fixed timestep `dt = 1/120 s ≈ 8.333 ms`).
- Player positions are measured at the **feet** (bottom of the collision sphere).

## Player State

A player's authoritative state consists of:

| Field | Type | Meaning |
|-------|------|---------|
| `position` | `Vec3` | World-space feet position (m) |
| `velocity` | `Vec3` | World-space linear velocity (m/s) |
| `grounded` | `bool` | True when in contact with the floor |
| `jump_ready` | `bool` | True when a jump command is accepted |
| `health` | `i32` | Current hit points |
| `lifecycle` | `enum` | `Active`, `Dead`, `Sleeping` |

## Movement Physics

The simulation advances one fixed timestep per tick. Each tick applies the
following steps in order:

### 1. Steering Acceleration

```
if grounded:
    acceleration = steering_acceleration
else:
    acceleration = steering_acceleration × air_control

velocity_x += input.move_x × acceleration × dt
velocity_z += input.move_z × acceleration × dt
```

**Constants:**
- `steering_acceleration = 48.0 m/s²`
- `air_control = 0.4` (airborne acceleration is 40% of grounded)
- `max_walk_speed = 7.2 m/s`
- Input axes are in `[-1, 1]`; diagonal input is normalized so magnitude ≤ 1.
- At 120 Hz, reaching 7.2 m/s from rest takes about 18 ticks (0.15 s).

### 2. Ground Friction

Applied only when grounded and input magnitude < `0.01` (neutral):

```
speed = sqrt(vx² + vz²)
delta = ground_friction × dt   // = 48.0 × (1/120) = 0.4 m/s per tick

if speed <= delta:
    velocity = (0, 0)
else:
    scale = (speed - delta) / speed
    velocity_x *= scale
    velocity_z *= scale
```

### 3. Gravity

```
velocity_y -= gravity × dt   // = 44.0 × (1/120) ≈ 0.3667 m/s per tick
```

**Constant:** `gravity = 44.0 m/s²` (20% below the previous 55.0).

### 4. Semi-Implicit Euler Integration

```
position_x += velocity_x × dt
position_y += velocity_y × dt
position_z += velocity_z × dt
```

### 5. Speed Clamp

```
speed = sqrt(vx² + vz²)
if speed > max_walk_speed:
    scale = max_walk_speed / speed
    velocity_x *= scale
    velocity_z *= scale
```

## Jumping

A jump is triggered only when `grounded == true && jump_ready == true`.

```
velocity_y = jump_velocity    // = 16.780942 m/s
grounded = false
jump_ready = false
```

`jump_ready` is re-armed to `true` when the client releases Mouse 2
(`jump = false` in the input command).

**Jump apex calculation:**

```
H_jump = 3.2 m (tuned apex)
v0 = sqrt(2 × g × H_jump) = sqrt(2 × 44 × 3.2) ≈ 16.780942 m/s
time_to_apex = v0 / g ≈ 0.381 s ≈ 46 ticks at 120 Hz
```

## Collision Resolution (Arena Contacts)

Applied after integration each tick, in order: floor, ceiling, walls.

### Floor Contact

```
if position.y < player_radius:
    position.y = player_radius
    if velocity.y < 0:
        velocity.y = 0
    grounded = true
```

### Ceiling Contact

```
if position.y > arena_height - player_radius:
    position.y = arena_height - player_radius
    if velocity.y > 0:
        velocity.y = 0
```

### Wall Contacts

For each wall (x = ±half_extent, z = ±half_extent):

```
if position.x < -horizontal_bound:
    position.x = -horizontal_bound
    if velocity.x < 0:
        velocity.x = -velocity.x × wall_restitution
if position.x > horizontal_bound:
    position.x = horizontal_bound
    if velocity.x > 0:
        velocity.x = -velocity.x × wall_restitution
```

Same for z axis. `wall_restitution = 0.3` (30% bounce).

## Hitboxes

Each active player has two spherical hitboxes computed from the authoritative
position:

| Hitbox | Position | Radius |
|--------|----------|--------|
| Head | `(x, y + 1.45, z)` | 0.30 m |
| Body | `(x, y + 0.90, z)` | 0.75 m |

Sleeping and dead players have no active hitboxes.

## Projectile Swept Collision

Projectiles advance one tick then their swept segment (previous position → new
position) is tested against all active player hitboxes using sphere-segment
intersection (Minkowski sum of projectile radius + hitbox radius).

The earliest intersection along the segment wins. Head takes priority over body
for the same player. A projectile hits at most one target per tick.

On hit:
- Projectile is removed (alive = false)
- Damage event emitted with `hit_location` and damage amount
- Nailgun: body = 5 HP, head = 30 HP

## Railgun Hitscan

Ray-vs-head/body-hitbox hitscan with arena wall occlusion:

- Ray from shooter origin along aim direction
- Ray-sphere intersection against head and body hitboxes
- Head takes priority over body for the same player
- Closest valid intersection wins
- Arena walls block the ray (rewind to historical positions at view_tick)
- Damage: 100 HP (instant kill at full health)

## Damage and Health

- Normal spawn/respawn health: **100 HP**
- Railgun body hit: **100 HP** (instant kill)
- Railgun headshot: **100 HP** (instant kill)
- Nailgun body hit: **5 HP**
- Nailgun headshot: **30 HP**
- Health pickup: **+1 HP**, accumulates without cap
- Health ≤ 0 → Dead → Sleeping after server tick → Respawn at 100 HP

## Numerical Tolerances

- Input magnitude threshold: `0.01` (below = neutral)
- Float comparisons: `1.0e-6` absolute tolerance
- Hit ray origin epsilon: `1.0e-4` (ignore intersections at/behind origin)
