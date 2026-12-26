# `sim` — deterministic fixed-timestep gameplay simulation

The simulation is server-authoritative and independent of Tokio, transport,
serialization and rendering. Callers advance it with explicit
[`Simulation::step`] calls; no wall-clock time is read here.

All distances are metres, times are seconds, and world space is right-handed
with +Y up (see `shared/protocol/PHASE1.md`).

## Modules

- [`spawn`]: deterministic golden-angle/radial spawn sequence.
- [`motion`]: steering, gravity, integration and speed limits.
- [`collision`]: positional correction and reflection against the arena.
- [`health`]: current hit points, healing and the damage application interface.
- [`damage`]: damage subtraction and death detection.
- [`lifecycle`]: death state and automatic respawn at a valid spawn point.
- [`pickup`]: server-authoritative health pickup spawning, collection and +1 HP
  healing.
- [`weapon`]: per-player weapon state and selection.
- [`hitscan`]: ray-vs-sphere hitscan collision with arena wall occlusion.
- [`railgun`]: railgun charge timing, fire validation and knockback.
- [`nailgun`]: per-player firing cadence (4 shots/second) and aim validation.
- [`projectile`]: server-authoritative physical nailgun projectiles
  (movement, lifetime, collision, damage).
- [`constants`]: centralized gameplay tuning values for weapons and projectiles.

## Health and combat (COMBAT-001 / WEAPON-001 / WEAPON-002)

Health is stored as [`i32`] on [`crate::game_contract::PlayerState`] and
**accumulates indefinitely: there is no maximum health cap** (see ADR-0008,
cumulative health).

- Spawn and respawn restore exactly [`crate::game_contract::DEFAULT_HEALTH`]
  (100 HP).
- Each health pickup heals exactly [`crate::sim::health::HEALTH_PICKUP_AMOUNT`]
  (1 HP). Pickups can be collected repeatedly.
- Damage is applied via [`crate::sim::damage::apply_damage`], which floors
  health at zero and reports whether the player was killed.
- A killed player transitions to [`crate::game_contract::LifecycleState::Dead`]
  and then to `Sleeping`, automatically respawning at the next valid spawn
  point with exactly 100 HP, emitting [`crate::game_contract::DeathEvent`] and
  [`crate::game_contract::RespawnEvent`].
- Health, damage, death, respawn and pickup collection are exclusively
  server-authoritative.

## Railgun (WEAPON-001)

The railgun is a server-authoritative hitscan weapon:

- Damage: exactly [`RAILGUN_DAMAGE`] (100 HP) per hit.
- Charge duration: [`RAILGUN_CHARGE_MS`] (2000 ms), server-tracked in
  simulation ticks.
- Hitscan, not a physical projectile: [`hitscan::trace_beam`] casts a ray from
  the shooter along the aim direction and returns the first valid
  intersection.
- Arena walls block the beam; only intersections inside the arena box are
  valid.
- The first valid player intersection along the aim direction wins; the
  shooter is never tested against themselves.
- A confirmed hit causes a trajectory-changing knockback impulse.
- Duplicate or replayed fire command sequences are rejected without applying
  damage.
- The client cannot claim a hit or damage; all hit/damage/knockback decisions
  are made here on the server.

Charge input semantics (press vs release) are unresolved (ADR-0010) and are
left to the caller: [`Railgun::start_charge`] records when charging begins,
and [`Railgun::is_charge_complete`] reports whether the configured duration
has elapsed at a given tick.

## Nailgun (WEAPON-002)

The nailgun is a server-authoritative projectile weapon:

- Damage: exactly [`NAILGUN_DAMAGE`] (5 HP) per hit.
- Fire cadence: [`NAILGUN_FIRE_INTERVAL_MS`] (250 ms), server-enforced.
- Server-simulated physical projectiles with deterministic movement.
- Server-side collision detection against players and walls.
- Projectiles expire after a configurable lifetime.
- Nailgun hits do not change target trajectory.

[`Simulation`]: crate::sim::Simulation
[`Simulation::step`]: crate::sim::Simulation::step
[`Simulation::apply_damage`]: crate::sim::Simulation::apply_damage
[`Simulation::respawn_player`]: crate::sim::Simulation::respawn_player
[`Simulation::respawn_dead_players`]: crate::sim::Simulation::respawn_dead_players
[`Simulation::update_pickups`]: crate::sim::Simulation::update_pickups
[`Simulation::pickup`]: crate::sim::Simulation::pickup
[`Simulation::pickups`]: crate::sim::Simulation::pickups
[`RAILGUN_DAMAGE`]: crate::game_contract::RAILGUN_DAMAGE
[`RAILGUN_CHARGE_MS`]: crate::game_contract::RAILGUN_CHARGE_MS
[`NAILGUN_DAMAGE`]: crate::game_contract::NAILGUN_DAMAGE
[`NAILGUN_FIRE_INTERVAL_MS`]: crate::game_contract::NAILGUN_FIRE_INTERVAL_MS
[`Railgun::start_charge`]: crate::sim::railgun::Railgun::start_charge
[`Railgun::is_charge_complete`]: crate::sim::railgun::Railgun::is_charge_complete
