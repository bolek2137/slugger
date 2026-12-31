# Renderer Contract

## Foundation
- WebGL 2 with `regl` as the initial selected abstraction.
- TypeScript client and GLSL shaders.
- No scene graph, ECS or full rendering/game engine.

## Timing boundary (ADR-0006)
- Render at the browser's available frame rate (independent, ideally 60+ FPS). Do not assume 120 FPS.
- Rendering frequency never determines gameplay physics or simulation step.
- Interpolate server snapshots using simulation tick information (120 Hz simulation baseline, 30 Hz initial snapshot target, 100 ms initial interpolation buffer target; all configurable per docs/ARCHITECTURE.md).
- Measure FPS over a 500 ms window and publish the HUD value at most once per window instead of writing a noisy per-frame value.
- Cosmetic projectiles use the measured animation-frame delta (bounded for tab stalls), not a fixed 16 ms step, so their visual speed is independent of render rate.
- Renderer consumes presentation state; it does not own or advance authoritative simulation.

## MVP renderables
- One static enclosed square arena with procedural wood floor and sheet-metal walls.
- Five ceiling industrial light fixtures with emissive panels and analytic reflections.
- Instanced player spheres.
- Instanced health pickups.
- Slim circular railgun beam with layered glow.
- Lightweight nailgun projectile rendering.
- HTML/CSS crosshair and HUD overlays.

## Humanoid presentation

- `client/src/renderer/humanoid.ts` renders a cosmetic multi-part humanoid: armored torso/pelvis, shoulders, neck, head, eyes, upper/lower arms, hands, thighs, shins, and boots.
- Head, limbs, and hands use smooth ellipsoid geometry; armor and boots use structured boxes. No external model assets are required.
- The visor block has been removed so the face is clear; eyes sit on the front of the head. Team colors are shaded per part, with skin tones and dark boots.
- Models face the synchronized camera yaw (converted to model-facing yaw), so stationary players make eye contact when aiming at each other. Movement direction remains the fallback when no yaw is available.
- Legs are proportioned so the boots touch the arena floor at the authoritative ground height; hitboxes remain server-authoritative and unchanged.
- A procedural walk cycle swings the thighs, shins, feet and arms with smoothed idle transitions. The animation is presentation-only.
- The model is presentation only. Server-authoritative head/body hitboxes and their positions/dimensions are unchanged, and hitbox debug rendering remains available.

## In-game scoreboard

- `client/src/renderer/scoreboard.ts` rasterizes names/scores into an offscreen canvas and composites it as a WebGL quad in the top-right of the game frame.
- The local player is highlighted; the texture is only redrawn when scoreboard content changes. The panel is 300 px wide (scaled down only on narrow viewports) with large title/subtitle/row fonts.
- There is no HTML scoreboard element. The scoreboard is part of the rendered game frame, not a DOM overlay.

## Cover obstacles

- `client/src/renderer/obstacles.ts` renders three dark-green metal boxes with a refined procedural brushed texture and dark edge outlines.
- Obstacle definitions match the server's authoritative `ARENA_OBSTACLES`: three 2.7 m tall axis-aligned boxes (1.5× gameplay character height, low enough to jump onto).
- The boxes block movement, railgun beams and nailgun projectiles; they are not cosmetic.
- Cosmetic nailgun projectiles are clipped at cover using the same padded box-segment intersection as the server, so visuals do not pass through visible boxes.
- Cosmetic projectiles follow the same world-space fire-time ray as the server; shooter velocity is not added, so they do not track a moving player model.
- Client weapon feedback is built from an immutable firing-time snapshot (`client/src/game/firing.ts`) captured once at click/fire time. The predicted railgun beam and cosmetic nailgun projectile copy that state; subsequent camera translation/rotation does not move or re-aim them.
- `client/src/renderer/materials.ts` generates the dark-green metal texture deterministically.

## Arena materials and lighting

- `client/src/renderer/materials.ts` generates deterministic wood and brushed-metal RGBA textures at startup; there are no external texture assets.
- Arena vertices carry UV coordinates and a material ID. The floor selects the wood texture and walls select sheet metal; the grid overlay is not drawn so the materials remain visible.
- `client/src/renderer/geometry.ts` creates five ceiling fixtures. Their emissive panels use an unlit shader so they remain visibly bright.
- The arena fragment shader applies ambient/directional fill plus five point lights with distance attenuation, diffuse lighting, and Blinn-Phong specular highlights. Wood has broader/weaker highlights; sheet metal has tighter/stronger reflections.
- Floor reflections of the ceiling fixtures are approximated analytically by reflecting the view ray to the ceiling plane and adding soft light pools. This is cosmetic; it does not affect authoritative gameplay.
- The railgun trace uses a 12-sided tube with a thin bright core, a wider halo, and a soft outer glow rather than a large square cross-section.

## Camera controller

The client uses a third-person follow camera (`client/src/renderer/camera.ts`):

- Fixed camera distance behind/above the player (`CAMERA_DISTANCE = 8`).
- Exponential smoothing (`blend = 1 - exp(-12 * dt)`) for smooth following; independent of render frame rate.
- Camera position clamped to arena bounds: X/Z within `[-(halfExtent - 0.5), halfExtent - 0.5]`, Y within `[1, height - 0.5]`. The camera follows the player through the 3.2 m jump apex and descent.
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
