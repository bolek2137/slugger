# `sim` — deterministic fixed-timestep gameplay simulation

The simulation is server-authoritative and independent of Tokio, transport,
serialization and rendering. Callers advance it with explicit
[`Simulation::step`] calls; no wall-clock time is read here.

## Modules

- [`spawn`]: deterministic golden-angle/radial spawn sequence.
- [`motion`]: steering, gravity, integration and speed limits.
- [`collision`]: positional correction and reflection against the arena.
- [`health`]: current hit points, healing and the damage application interface.
- [`damage`]: damage subtraction and death detection.
- [`lifecycle`]: death state and automatic respawn at a valid spawn point.
- [`pickup`]: server-authoritative health pickup spawning, collection and +1 HP
  healing.

## Health and combat (COMBAT-001)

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
  and automatically respawns at the next valid spawn point with exactly 100 HP,
  emitting [`crate::game_contract::DeathEvent`] and
  [`crate::game_contract::RespawnEvent`].
- Health, damage, death, respawn and pickup collection are exclusively
  server-authoritative.

## Public surface

The public surface is [`Simulation`], which implements
[`crate::game_contract::SimulationApi`]. Combat-specific methods on
[`Simulation`]:

- [`Simulation::apply_damage`] — apply damage to a player.
- [`Simulation::respawn_player`] / [`Simulation::respawn_dead_players`] —
  automatic respawn of dead players.
- [`Simulation::update_pickups`] — pickup spawning, collection and despawn.
- [`Simulation::pickup`] / [`Simulation::pickups`] — inspect tracked pickups.

All distances are metres, times are seconds, and world space is right-handed
with +Y up (see `shared/protocol/PHASE1.md`).
