# Simulation module

Deterministic fixed-timestep gameplay simulation. The simulation is
server-authoritative and independent of Tokio, transport, serialization and
rendering. Callers advance it with explicit [`Simulation::step`] calls; no
wall-clock time is read here.

All distances are metres, times are seconds, and world space is right-handed
with +Y up (see `shared/protocol/PHASE1.md`).

## Modules

- [`spawn`]: deterministic golden-angle/radial spawn sequence.
- [`motion`]: steering, gravity, integration and speed limits.
- [`collision`]: positional correction and reflection against the arena.
- [`weapon`]: per-player weapon state and selection.
- [`hitscan`]: ray-vs-sphere hitscan collision with arena wall occlusion.
- [`railgun`]: railgun charge timing, fire validation and knockback.

## Public surface

The public surface is [`Simulation`], which implements
[`crate::game_contract::SimulationApi`]. Players are stored in a `BTreeMap` so
both update order and snapshots are deterministic and sorted by ascending
[`PlayerId`]. Held input persists until replaced; neutral input does not damp
momentum.

## Railgun (Phase 2 combat)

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

[`Simulation`]: crate::sim::Simulation
[`Simulation::step`]: crate::sim::Simulation::step
[`RAILGUN_DAMAGE`]: crate::game_contract::RAILGUN_DAMAGE
[`RAILGUN_CHARGE_MS`]: crate::game_contract::RAILGUN_CHARGE_MS
[`Railgun::start_charge`]: crate::sim::railgun::Railgun::start_charge
[`Railgun::is_charge_complete`]: crate::sim::railgun::Railgun::is_charge_complete
