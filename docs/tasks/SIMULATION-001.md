# SIMULATION-001 — Headless movement and arena physics

## Goal
Implement server-side fixed-timestep ball movement and wall bounce in a headless testable module.

## Scope
- Player state and centralized tuning constants.
- Fixed 120 Hz authoritative simulation loop (`dt = 1/120 s`, ~8.333 ms) with monotonic simulation tick.
- Accumulator-based fixed-step advancement; no variable frame time as physics timestep.
- Bounded catch-up (`max_catch_up_steps` initial 8) with tick-overrun detection/reporting.
- Arena bounds and sphere collision against walls.
- Continuous momentum-preserving bounce behavior.
- Limited WASD trajectory influence.
- Reproducible deterministic simulation tests.

## Non-goals
- Renderer.
- Network transport.
- Client prediction.
- Weapons unless required by a separately assigned task.

## Dependencies
BOOTSTRAP-001 and agreed simulation/timing contracts (ADR-0006, `docs/SIMULATION.md`, `docs/ARCHITECTURE.md`).

## Interfaces and assumptions
- Simulation rate baseline is 120 Hz (configurable constant, not scattered literals). Snapshot/input/render rates are independent.
- Simulation module has no rendering/DOM/transport dependencies.
- Inputs are explicit data structures.

## Acceptance criteria
- [ ] Fixed 120 Hz timestep (`1/120 s`) is used; variable frame delta never advances physics.
- [ ] Monotonic simulation tick increments once per fixed step.
- [ ] Catch-up is bounded to configured max steps; overrun is detected and reported (not silently skipped).
- [ ] Headless tests cover deterministic same-input runs, all arena walls and corners.
- [ ] Player does not stop moving under normal gameplay.
- [ ] Control influence is bounded and documented.
- [ ] Simulation is independent of rendering/networking.
- [ ] Units and tuning constants are centralized.

## Required tests
- Unit/integration simulation tests for fixed timestep value/derivation, tick progression, deterministic identical-input sequence, catch-up bound, overrun reporting, and render-frequency independence.
- Existing gameplay regression cases relevant to movement/bounce.
- `./scripts/check.sh` passes.

## Documentation requirements
- Update `docs/SIMULATION.md` and `docs/TESTING.md` for any new test commands/procedures.
- Record any material timing decision change via ADR (do not silently change 120 Hz baseline).

## Handover
Use the format in `docs/AGENT_WORKFLOW.md`.
