# RENDERER-001 — MVP renderer prototype

## Goal
Render the simple enclosed arena and basic dynamic objects with WebGL 2 + regl.

## Scope
- Static arena geometry.
- Camera.
- Instanced player spheres.
- Simple lighting and restrained shadows.
- Basic railgun beam visual.
- Crosshair overlay integration point.
- Debug counters for draw calls/frame timing where practical.
- Rendering loop independent of simulation tick (browser frame rate, ideally 60+ FPS).

## Non-goals
- Gameplay simulation.
- Network code.
- Elaborate effects or assets.
- Scene graph/ECS.

## Dependencies
BOOTSTRAP-001 and agreed renderer interfaces (ADR-0001, ADR-0006 timing boundary).

## Interfaces and assumptions
- Renderer consumes presentation/snapshot state; it does not own gameplay physics.
- Client rendering FPS is independent and must not drive simulation. Simulation baseline is 120 Hz server-side.
- Interpolation of authoritative snapshots uses simulation tick information (100 ms initial buffer target, configurable) when networking is integrated.

## Acceptance criteria
- [ ] Chromium and Firefox render correctly.
- [ ] Static arena geometry is not re-uploaded every frame.
- [ ] Repeated balls use instancing where appropriate.
- [ ] No obvious per-frame allocation churn in renderer hot path.
- [ ] Render loop is independent of simulation tick / fixed timestep.
- [ ] Basic performance measurements are recorded.

## Required tests
- Existing client unit tests pass; add renderer unit tests for pure helpers where practical.
- Browser verification in Chromium and Firefox (manual or scripted per `docs/TESTING.md`).
- `./scripts/check.sh` passes.

## Documentation requirements
- Update `docs/RENDERER.md` and `docs/TESTING.md` for any new verification procedure.

## Handover
Use the format in `docs/AGENT_WORKFLOW.md`.
