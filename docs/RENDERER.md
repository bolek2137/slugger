# Renderer Contract

## Foundation
- WebGL 2 with `regl` as the initial selected abstraction.
- TypeScript client and GLSL shaders.
- No scene graph, ECS or full rendering/game engine.

## MVP renderables
- One static enclosed square arena.
- Instanced player spheres.
- Instanced health pickups.
- Simple beam/line effect for railgun.
- Lightweight nailgun projectile rendering.
- HTML/CSS crosshair and HUD overlays.

## Performance rules
- Upload static geometry once.
- Reuse GPU buffers.
- Use instancing for repeated geometry.
- Avoid per-frame allocation and garbage creation.
- Reuse typed arrays and scratch storage.
- Batch compatible draw calls.
- Avoid unnecessary material/shader switches.
- Frustum-cull dynamic objects where useful; no elaborate visibility system for one room.
- Keep shadows simple; profile before adding cost.
- No fireworks, volumetric lighting, expensive post-processing or particle-heavy effects.

## Required measurements
Record browser, GPU, resolution, scene conditions and build commit when benchmarking:
- Frame time (median and high percentile).
- CPU time where measurable.
- Draw calls.
- GPU memory estimates where available.
- JS heap/memory observations.
- Startup/bundle size.

Do not claim a performance improvement without a repeatable before/after measurement.
