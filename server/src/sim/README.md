# `server/src/sim` — deterministic fixed-timestep gameplay simulation

The simulation is server-authoritative and deliberately independent of Tokio,
transport, serialization and rendering. Callers advance it with explicit
[`Simulation::step`] calls; no wall-clock time is read here.

## Modules

- [`spawn`]: deterministic golden-angle/radial player spawn sequence.
- [`motion`]: steering, gravity, integration and speed limits.
- [`collision`]: positional correction and reflection against the arena walls,
  floor and ceiling.
- [`nailgun`]: per-player nailgun firing cadence (4 shots/second, i.e. a 250 ms
  minimum interval enforced against the monotonic simulation tick) and aim
  validation.
- [`projectile`]: server-authoritative physical nailgun projectiles — movement,
  lifetime expiry, maximum range, arena-bounds culling and player-sphere
  collision. On hit, configured damage is applied to the authoritative player
  state and an authoritative damage event is emitted.
- [`constants`]: centralized gameplay tuning values for weapons and projectiles
  (speed, lifetime, range, collision radius). Nailgun damage (5 HP) and the
  fire interval (250 ms) are defined in the Lead-owned
  [`crate::game_contract`] and re-used here rather than duplicated.

## Public surface

The public surface is [`Simulation`], which implements
[`crate::game_contract::SimulationApi`]. In addition to the trait methods,
`Simulation` exposes:

- [`Simulation::fire_nailgun`] — validates a nailgun fire intent (cadence +
  aim) and spawns a server-authoritative projectile, returning a
  [`crate::game_contract::ShotResult`].
- [`Simulation::take_damage_events`] — drains the authoritative damage events
  produced by the most recent step.

## Nailgun design notes

- Damage: exactly 5 HP per hit ([`crate::game_contract::NAILGUN_DAMAGE`]).
- Firing rate: exactly 4 shots/second
  ([`crate::game_contract::NAILGUN_FIRE_INTERVAL_MS`] = 250 ms), enforced
  per-player against the simulation tick clock.
- Nailgun hits do **not** change target trajectory (knockback is zero).
- Projectile speed, lifetime, range and collision radius are open tuning
  decisions (ADR-0011 is proposed, not decided). They live in
  [`constants`] so they can be rebalanced in one place.

## Coordination

- [`crate::game_contract`] is Lead-owned and must not be edited here. It
  already declares `WeaponId::Nailgun`, `NAILGUN_DAMAGE`, `NAILGUN_FIRE_INTERVAL_MS`,
  `DamageEvent`, `ShotResult` and `ProjectileState`.
- Health/death/respawn and the formal damage interface are owned by COMBAT-001
  (`health.rs`, `damage.rs`, `lifecycle.rs`, `pickup.rs`). Until COMBAT-001 is
  implemented, the projectile system applies damage directly to authoritative
  player health and emits `DamageEvent`s; this is the integration point for
  COMBAT-001's damage interface.
- Railgun/hitscan (`railgun.rs`, `hitscan.rs`, `weapon.rs`) is owned by
  WEAPON-001 and is not implemented in this module yet.

## Testing

Unit tests live as `#[cfg(test)]` modules inside each sim file. Integration
tests live in `server/tests/nailgun_cadence.rs` and
`server/tests/projectile_sim.rs` and exercise the public simulation API
end-to-end (cadence enforcement, hit/miss, damage amount, knockback).

Run from the repository root:

```bash
cargo test --manifest-path server/Cargo.toml
cargo clippy --manifest-path server/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path server/Cargo.toml -- --check
cargo build --manifest-path server/Cargo.toml --release
```

or the canonical `./scripts/check.sh`.
