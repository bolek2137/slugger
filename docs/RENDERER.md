# Renderer Contract

## Foundation
- WebGL 2 with `regl` as the initial selected abstraction.
- TypeScript client and GLSL shaders.
- No scene graph, ECS or full rendering/game engine.

## Timing boundary (ADR-0006)
- Render at the browser's available frame rate (independent, ideally 60+ FPS). Do not assume 120 FPS.
- Rendering frequency never determines gameplay physics or simulation step.
- Interpolate server snapshots using simulation tick information (120 Hz simulation baseline, 30 Hz initial snapshot target, 100 ms initial interpolation buffer target; all configurable per docs/ARCHITECTURE.md).
- Renderer consumes presentation state; it does not own or advance authoritative simulation.

## MVP renderables
- One static enclosed square arena.
- Instanced player spheres.
- Instanced health pickups.
- Simple beam/line effect for railgun.
- Lightweight nailgun projectile rendering.
- HTML/CSS crosshair and HUD overlays.

## Camera controller

The client uses a third-person follow camera (`client/src/renderer/camera.ts`):

- Fixed camera distance behind/above the player (`CAMERA_DISTANCE = 8`).
- Exponential smoothing (`blend = 1 - exp(-12 * dt)`) for smooth following; independent of render frame rate.
- Camera position clamped to arena bounds: X/Z within `[-(halfExtent - 0.5), halfExtent - 0.5]`, Y within `[1, height - 0.5]`. With the 45 m arena height, the camera follows the player through a 36 m jump apex and descent without clipping into the floor, walls, or ceiling.
- Mouse look (pointer lock) drives yaw/pitch; pitch is clamped to `[-1.35, 1.35]` radians.
- Camera yaw/pitch matches the aim direction used for firing.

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
