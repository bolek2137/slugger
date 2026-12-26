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

## Non-goals
- Gameplay simulation.
- Network code.
- Elaborate effects or assets.
- Scene graph/ECS.

## Dependencies
BOOTSTRAP-001 and agreed renderer interfaces.

## Acceptance criteria
- [ ] Chromium and Firefox render correctly.
- [ ] Static arena geometry is not re-uploaded every frame.
- [ ] Repeated balls use instancing where appropriate.
- [ ] No obvious per-frame allocation churn in renderer hot path.
- [ ] Basic performance measurements are recorded.
