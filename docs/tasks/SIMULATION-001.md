# SIMULATION-001 — Headless movement and arena physics

## Goal
Implement server-side fixed-timestep ball movement and wall bounce in a headless testable module.

## Scope
- Player state and centralized tuning constants.
- Arena bounds and sphere collision against walls.
- Continuous momentum-preserving bounce behavior.
- Limited WASD trajectory influence.
- Reproducible simulation tests.

## Non-goals
- Renderer.
- Network transport.
- Client prediction.
- Weapons unless required by a separately assigned task.

## Acceptance criteria
- [ ] Headless tests cover all arena walls and corners.
- [ ] Player does not stop moving under normal gameplay.
- [ ] Control influence is bounded and documented.
- [ ] Simulation is independent of rendering/networking.
- [ ] Units and tuning constants are centralized.
