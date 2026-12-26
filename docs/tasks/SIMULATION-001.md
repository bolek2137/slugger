# SIMULATION-001 — Movement Physics

## Goal

Implement a standalone deterministic fixed-timestep Rust simulation for continuously moving/bouncing sphere players.

## Context

Binding interfaces: `server/src/game_contract.rs`, `shared/protocol/PHASE1.md`, `docs/GAME_RULES.md`, `docs/SIMULATION.md`, ADR-0002 and ADR-0006 (fixed 120 Hz timing).

Implementation language: Rust only. This is the authoritative simulation inside the Rust/Tokio server process. No TypeScript/Node.js simulation, server runtime, WASM bridge or duplicated authoritative logic is permitted.

## Scope

- `Simulation` implementation and module organization under `server/src/sim/`.
- Fixed 120 Hz baseline timestep (`1/120 s`) and monotonic simulation tick.
- Reusable accumulator/catch-up helper with configurable max steps (initial 8) and overrun reporting.
- Player lifecycle: deterministic valid spawn, active state, removal.
- Continuous momentum, gravity and vertical floor/ceiling bounce.
- Sphere-vs-arena-wall collision with no penetration.
- Limited world-space WASD steering and centralized tuning values.
- Strict input/sequence validation and disconnect cleanup support.
- Deterministic multi-player update order.

## Non-goals

- Networking, serialization, renderer, client prediction.
- Weapons, health, damage, respawn gameplay, pickups, maps/platforms.
- Editing Lead-owned `game_contract.rs` or server runtime files.

## Owner

Simulation agent.

## Base commit

`work/phase-1-integration` contract commit recorded by the Lead at worktree creation.

## Worktree / branch

`/home/aiagent/slugger-simulation` / `work/simulation-001-movement`

## Dependencies

- Accepted local bootstrap validation baseline.
- Lead-owned server contract.

## Owned files

- `server/src/sim/**`
- `server/tests/simulation_*.rs`
- `server/src/sim/README.md` (create)

No other files. Do not edit `server/src/lib.rs`, `game_contract.rs`, Cargo manifests or network files.

## Interfaces and assumptions

Implement `pub struct Simulation` with inherent methods matching `SimulationApi`, and implement `SimulationApi for Simulation`:

- `new(config)`, `add_player`, `remove_player`, `set_input`, `step`, `tick`, `player`, `snapshot`.
- Baseline config: `DEFAULT_TICK_RATE_HZ = 120`, `DEFAULT_INPUT_RATE_HZ = 60`, `DEFAULT_MAX_CATCH_UP_STEPS = 8`, `timestep_seconds = 1/120`.
- Implement `FixedStepAccumulator` from `game_contract.rs` for runtime catch-up; it must never feed variable elapsed time into physics.
- Input sequence must be strictly greater than the player's last accepted sequence; first sequence must be >= 1.
- Held input persists until replaced; neutral input does not damp momentum.
- Players are updated in ascending `PlayerId` order and snapshots are sorted.

Use this deterministic step order per player:

1. Apply horizontal steering acceleration from held input.
2. Apply vertical gravity.
3. Integrate position using the configured fixed timestep.
4. Resolve floor/ceiling/wall contacts with positional correction and reflection.
5. Clamp horizontal speed to configured bounds, preserving direction.
6. Increment the simulation tick after all players.

Initial horizontal velocity must be non-zero and deterministic from spawn ordinal. Use a deterministic golden-angle/radial spawn sequence so any number of players can join without overlapping spawn points. Clamp horizontal speed at the minimum if numerical/input effects would stop a player. Test expected values at public-API boundaries rather than relying on wall-clock time.

## Acceptance criteria

- [ ] Fixed 120 Hz timestep is used; monotonic tick advances once per fixed step.
- [ ] Catch-up is bounded and overruns are counted/reported; variable frame time never advances physics.
- [ ] Player moves continuously without input and cannot voluntarily stop.
- [ ] WASD influence is bounded, documented and never client-coordinate based.
- [ ] All walls, floor/ceiling and corners keep the sphere inside the arena.
- [ ] Momentum and configurable restitution behavior are tested.
- [ ] Multiple players update deterministically in one simulation.
- [ ] Invalid axes, malformed magnitudes and stale/duplicate sequences are rejected without state change.
- [ ] Removed players no longer update.
- [ ] Simulation has no Tokio/network/render dependency.
- [ ] Authoritative simulation and movement/collision tests execute in Rust, not through a browser or Node process.

## Required tests

- Fixed timestep value/derivation, monotonic tick progression, catch-up bound and overrun reporting.
- Independence from render/network frame rate.
- Initial state and valid spawn.
- Continuous movement without input.
- Each steering axis and combined normalization assumptions.
- All four walls, vertical bounce, corner collision and no penetration.
- Momentum/speed bounds over long runs.
- Fixed-timestep consistency.
- Multiple-player deterministic order.
- Invalid input, stale/duplicate sequence and disconnected player input.

## Documentation

Create `server/src/sim/README.md` documenting actual module structure, units, step order, tuning and test commands. Propose canonical docs updates in handover; Lead owns shared docs.

## Handover

Use the format in `docs/AGENT_WORKFLOW.md`, including base/final commits, exact commands and actual results.