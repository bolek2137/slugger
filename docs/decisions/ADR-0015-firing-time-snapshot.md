# ADR-0015: Generic Firing-Time Snapshot for Weapon Trajectories

- Status: Accepted
- Date: 2026-12-31
- Related: ADR-0002 (server authority), ADR-0005 (hitscan railgun), ADR-0014 (movement)

## Context

Nailgun shots fired while the player was moving appeared to track the player.
FIX-020 had added horizontal shooter velocity to the projectile to keep it near
the moving crosshair. That made the projectile retain the player's lateral
velocity, so it maintained its offset from the moving shooter instead of
following a fixed world-space path. FIX-021 removed the direct inheritance.

The requirement is now broader than one weapon: a shot must never remain
parented to or derive its trajectory from a live shooter/camera transform after
firing. The railgun must also be verified on its actual hitscan path.

## Decision

Introduce a generic immutable firing-time snapshot and make both weapon types
consume it.

### Contract

A snapshot captures, once per accepted firing event:

- World-space origin (the eye/fire position).
- Normalized world-space direction.

It deliberately does not contain shooter velocity. No current weapon requires
velocity-based firing mechanics. A future weapon that does must add an explicit,
documented extension instead of silently inheriting movement.

### Server

`sim/weapon_path.rs` owns `FiringSnapshot` and its `capture`, `point_at`, and
`velocity` helpers. `Simulation::fire_nailgun` captures the snapshot and passes it
to `ProjectileSystem::spawn_from_snapshot`; the projectile then copies its own
position/velocity and integrates without reading the shooter's transform.
`Simulation::fire_railgun`, `network::world` (the live railgun path), and
`Railgun::fire_with_snapshot` resolve hitscan from the captured origin and
direction immediately at fire time. The railgun remains hitscan.

`FiringSnapshot::capture` adds the authoritative eye offset to the player
position. `FiringSnapshot::from_world_ray` is available for callers that already
hold a world-space eye ray.

### Client

`client/src/game/firing.ts` provides the equivalent browser-side
`FiringSnapshot` and `captureFiringSnapshot`. `main.ts` captures one snapshot per
fire input and uses it for:

- Nailgun cosmetic origin and velocity.
- Railgun predicted beam origin and direction.

The snapshot copies and freezes origin/direction. Later camera movement or
rotation cannot mutate an in-flight cosmetic or a predicted beam. Remote
projectiles use the server's `projectileSpawn` position/velocity directly.

## Verification

- Server simulation tests move and rotate the shooter after firing and compare
  projectile trajectories against a stationary-shooter control for right, left,
  forward, backward, forward+right, forward+left, and jump cases.
- Railgun tests resolve a hit from a captured snapshot, then move/rotate the
  shooter and confirm the result remains on the original ray.
- Client tests mutate camera state after capture and confirm the snapshot and
  derived velocity are unchanged.
- Existing projectile collision, railgun, network, and renderer suites remain
  part of canonical validation.

## Consequences

- The invariant is reusable by future weapons instead of being a nailgun-only
  fix.
- Hitscan and projectile weapons retain their different implementations and
  gameplay semantics.
- Client and server still communicate only through protocol v4; no protocol
  change is required.
- Client tuning is centralized in `client/src/config.ts`; authoritative gameplay
  tuning remains in Rust config/constants.