# Renderer boundary

Owns WebGL 2 context creation, `regl` setup, GLSL ES 3.00 shaders, buffers,
render passes, camera and draw calls. This is browser-only TypeScript; it does
not simulate gameplay or host a server.

## Phase 1 modules

- `index.ts`: public renderer entry point (`createGameRenderer`,
  `createCameraController`, geometry/math helpers).
- `gameRenderer.ts`: arena/grid/sphere passes, instancing, resize and diagnostics.
- `geometry.ts`: static floor/walls, floor grid, unit sphere and reusable player
  instance packing.
- `camera.ts`: mouse-look/pointer-lock camera and target follow.
- `math.ts`: column-major perspective/look-at/multiply helpers.
- `context.ts`: explicitly acquires a WebGL 2 context. `regl` 2.1.1's own
  factory requests WebGL 1, so the context is created here and passed to `regl`.
- `scene.ts`, `createRenderer.ts`: preserved BOOTSTRAP-001 diagnostic scene and
  tests.

Static arena geometry is uploaded once. Player spheres use instancing with a
reused dynamic instance buffer. Render cadence is browser-driven; it is
independent of the 120 Hz authoritative server simulation and 30 Hz snapshots.
No WebGL shadow maps, post-processing, scene graph, ECS or engine is used.

## Verification

Pure geometry/math/camera tests run under Vitest. Full scene verification is
performed by the Lead through the integrated client in Chromium and Firefox
using `scripts/verify_browser.py` and `scripts/verify_multiplayer.py`; any
environment limitation is reported explicitly.
