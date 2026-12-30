# Collision Reference Cases — SLUGGER

This document defines deterministic reference cases for collision testing.
Each case provides exact input parameters and expected results. Implementations
must reproduce these values exactly (within documented tolerances).

All tests use the fixed 120 Hz timestep (`dt = 1/120 s`).

## Constants Used in Tests

| Constant | Value | Source |
|----------|-------|--------|
| `NAILGUN_PROJECTILE_SPEED` | 30.0 m/s | `constants.rs` |
| `NAILGUN_PROJECTILE_COLLISION_RADIUS` | 0.15 m | `constants.rs` |
| `HITBOX_HEAD_RADIUS_M` | 0.30 m | `constants.rs` |
| `HITBOX_BODY_RADIUS_M` | 0.75 m | `constants.rs` |
| `HITBOX_HEAD_OFFSET_Y_M` | 1.45 m | `constants.rs` |
| `HITBOX_BODY_OFFSET_Y_M` | 0.90 m | `constants.rs` |
| `PLAYER_RADIUS_M` | 0.75 m | `constants.rs` |
| `ARENA_HALF_EXTENT` | 24.0 m | `constants.rs` |
| `ARENA_HEIGHT` | 45.0 m | `constants.rs` |
| `GRAVITY_M_S2` | 44.0 m/s² | `constants.rs` |
| `JUMP_VELOCITY_M_S` | 16.780942 m/s | `constants.rs` |
| `DEFAULT_TICK_RATE_HZ` | 120 Hz | `game_contract.rs` |
| `DT` | 1/120 s ≈ 0.008333 s | `ADR-0006` |

## Test Case CC-1: Swept Projectile Hits Player Body

**Scenario:** Projectile travels along +X at body height, target directly ahead.

| Parameter | Value |
|-----------|-------|
| Projectile origin | `(0.0, 0.90, 0.0)` |
| Projectile direction | `(1.0, 0.0, 0.0)` |
| Projectile speed | 30.0 m/s |
| Target feet position | `(5.0, 0.0, 0.0)` |
| Target body center | `(5.0, 0.90, 0.0)` |
| Body radius | 0.75 m |
| Projectile radius | 0.15 m |
| Expected | Hit body, damage = 5 HP |

**Expected tick:** Projectile travels from x=0 toward x=5. Body sphere spans
x ∈ [4.25, 5.75]. First contact at x = 4.25, which occurs at
t = 4.25 / 30 = 0.1417 s = 17 ticks.

## Test Case CC-2: Swept Projectile Hits Player Head

**Scenario:** Projectile travels along +X at head height.

| Parameter | Value |
|-----------|-------|
| Projectile origin | `(0.0, 1.45, 0.0)` |
| Projectile direction | `(1.0, 0.0, 0.0)` |
| Target feet position | `(5.0, 0.0, 0.0)` |
| Target head center | `(5.0, 1.45, 0.0)` |
| Head radius | 0.30 m |
| Expected | Hit head, damage = 30 HP |

## Test Case CC-3: Swept Collision Prevents Tunneling

**Scenario:** Fast projectile passes through a thin hitbox in one tick.

| Parameter | Value |
|-----------|-------|
| Projectile origin | `(0.0, 1.45, 0.0)` |
| Projectile direction | `(1.0, 0.0, 0.0)` |
| Target feet position | `(0.20, 0.0, 0.0)` |
| Head center | `(0.20, 1.45, 0.0)` |
| Head radius | 0.30 m |
| Head box x-span | [-0.10, 0.50] |
| Projectile travel per tick | 0.25 m |
| Expected | Hit detected in first tick (t = 0 within [0,1]) |

## Test Case CC-4: Head Takes Priority Over Body

**Scenario:** Projectile passes through both head and body hitboxes.

| Parameter | Value |
|-----------|-------|
| Projectile origin | `(0.0, 1.45, 0.0)` |
| Target feet position | `(5.0, 0.0, 0.0)` |
| Head center | `(5.0, 1.45, 0.0)` |
| Body center | `(5.0, 0.90, 0.0)` |
| Expected | Hit = Head (head takes priority) |

## Test Case CC-5: Owner Excluded

**Scenario:** Projectile cannot hit its own owner.

| Parameter | Value |
|-----------|-------|
| Projectile owner | PlayerId(1) |
| Target at projectile path | PlayerId(1) |
| Expected | No hit (owner excluded) |

## Test Case CC-6: Dead Player Not Hit

**Scenario:** Dead player has no hitbox.

| Parameter | Value |
|-----------|-------|
| Target lifecycle | `Dead` |
| Expected | No hit (no hitbox) |

## Test Case CC-7: Sleeping Player Not Hit

**Scenario:** Sleeping player has no hitbox.

| Parameter | Value |
|-----------|-------|
| Target lifecycle | `Sleeping` |
| Expected | No hit (no hitbox) |

## Test Case CC-8: One Projectile, One Hit

**Scenario:** Two players at same position; projectile hits only one.

| Parameter | Value |
|-----------|-------|
| Target 1 position | `(5.0, 0.10, 0.0)` |
| Target 2 position | `(5.0, 0.10, 0.0)` |
| Expected | Exactly 1 hit event |

## Test Case CC-9: Wall Occlusion Stops Projectile

**Scenario:** Projectile aimed toward wall; wall stops it before reaching player behind wall.

| Parameter | Value |
|-----------|-------|
| Arena half_extent | 3.0 m |
| Wall x-bound | 3.0 m |
| Player at x > 3.0 | Not reachable |
| Expected | No damage to player behind wall |

## Test Case CC-9b: Wall Blocks Player Behind Wall (Hitscan)

**Scenario:** Railgun beam aimed at player behind arena wall.

| Parameter | Value |
|-----------|-------|
| Arena half_extent | 24.0 m |
| Player position | `(100.0, 0.0, 0.0)` (beyond wall) |
| Expected | `hit = false`, `wall_blocked = true` |

## Test Case CC-10: Segment Tangent to Hitbox

**Scenario:** Projectile segment tangent to head hitbox (distance = radius).

| Parameter | Value |
|-----------|-------|
| Segment | `(-2, 1, 0)` → `(2, 1, 0)` |
| Sphere center | `(0, 0, 0)` |
| Sphere radius | 1.0 |
| Expected | Hit at t = 0.5 (tangent point) |

## Test Case CC-11: Zero-Length Segment Inside Sphere

**Scenario:** Zero-length projectile segment starts inside hitbox.

| Parameter | Value |
|-----------|-------|
| Start | `(0, 0, 0)` |
| End | `(0, 0, 0)` |
| Sphere center | `(0, 0, 0)` |
| Sphere radius | 0.5 |
| Expected | Hit at t = 0.0 |

## Test Case CC-12: Zero-Length Segment Outside Sphere

**Scenario:** Zero-length segment outside sphere.

| Parameter | Value |
|-----------|-------|
| Start | `(2.0, 0.0, 0.0)` |
| End | `(2.0, 0.0, 0.0)` |
| Sphere center | `(0, 0, 0)` |
| Sphere radius | 0.5 |
| Expected | No hit |

## Test Case CC-13: Segment Starts Inside Sphere

**Scenario:** Projectile spawns inside hitbox.

| Parameter | Value |
|-----------|-------|
| Start | `(0.0, 0.0, 0.0)` |
| End | `(2.0, 0.0, 0.0)` |
| Sphere center | `(0.0, 0.0, 0.0)` |
| Sphere radius | 0.5 |
| Expected | Hit at t = 0.0 |

## Test Case CC-14: Projectile Starts on Boundary

**Scenario:** Projectile starts exactly on hitbox surface.

| Parameter | Value |
|-----------|-------|
| Start | `(1.0, 0.0, 0.0)` |
| End | `(2.0, 0.0, 0.0)` |
| Sphere center | `(0.0, 0.0, 0.0)` |
| Sphere radius | 1.0 |
| Expected | Hit at t = 0.0 |

## Test Case CC-15: Two Targets Along Path

**Scenario:** Two players aligned along projectile path; nearest wins.

| Parameter | Value |
|-----------|-------|
| Projectile origin | `(0.0, 0.90, 0.0)` |
| Direction | `(1.0, 0.0, 0.0)` |
| Target 1 (near) | `(5.0, 0.10, 0.0)` (body center y=1.0) |
| Target 2 (far) | `(10.0, 0.10, 0.0)` |
| Expected | Hit PlayerId(2) at body |

## Test Case CC-16: Projectile Lifetime Expires

**Scenario:** Projectile lifetime (2.0 s) expires before hitting anything.

| Parameter | Value |
|-----------|-------|
| Projectile speed | 30.0 m/s |
| Lifetime | 2.0 s |
| Expected | Projectile expires after 240 ticks, no damage |

## Test Case CC-17: Projectile Max Range

**Scenario:** Projectile reaches maximum range (60 m).

| Parameter | Value |
|-----------|-------|
| Projectile speed | 30.0 m/s |
| Max range | 60.0 m |
| Travel time | 2.0 s |
| Expected | Projectile culled at max range |

## Test Case CC-18: Wall Collision - Direct Hit

**Scenario:** Projectile fired directly at wall.

| Parameter | Value |
|-----------|-------|
| Arena half_extent | 3.0 m |
| Wall x-bound | 3.0 m |
| Projectile origin | `(0.0, 0.90, 0.0)` |
| Direction | `(1.0, 0.0, 0.0)` |
| Expected | Projectile stops at wall, no player damage |

## Test Case CC-19: Wall Blocks Player Behind Wall

**Scenario:** Player positioned behind arena wall from shooter.

| Parameter | Value |
|-----------|-------|
| Arena half_extent | 3.0 m |
| Player at x=10.0 (beyond wall) |
| Expected | No damage to player |

## Test Case CC-20: Owner Not Hit by Own Projectile

**Scenario:** Projectile cannot damage its own owner.

| Parameter | Value |
|-----------|-------|
| Owner = PlayerId(1) |
| Target = PlayerId(1) |
| Expected | No hit |

## Numerical Edge Cases

| Case | Description | Expected |
|------|-------------|----------|
| Zero-length segment inside sphere | Start == end, inside sphere | Hit at t = 0 |
| Zero-length segment outside sphere | Start == end, outside sphere | No hit |
| NAN aim direction | Non-finite aim vector | Rejected |
| Infinite aim direction | Non-finite aim vector | Rejected |
| Near-parallel ray/plane | Direction nearly parallel to wall | No false hit |

## Reference Implementation Notes

- Swept collision uses quadratic ray-sphere intersection with Minkowski-sum radius (projectile_radius + hitbox_radius).
- Head takes priority over body when both overlap for the same player.
- Sleeping/dead players return `None` from `compute_player_hitboxes()` and cannot be hit.
- Projectile owner is excluded from collision targets.
- A projectile produces at most one damage event per tick.
