# Renderer boundary

Owns WebGL 2 context creation, `regl` setup, GLSL ES 3.00 shaders, buffers,
render passes and draw calls. Currently renders only a single colored triangle
as the BOOTSTRAP-001 proof of concept.

- `context.ts`: explicitly acquires a WebGL 2 context. `regl` 2.1.1's own
  factory requests WebGL 1, so the context is created here and passed to `regl`.
- `scene.ts`: shader sources, static vertex data, clear color and error formatting.
- `createRenderer.ts`: `regl` command creation and `render()` / `destroy()` lifecycle.

Non-goals: no scene graph, no game engine, no gameplay rendering, no camera or
arena geometry yet. Future arena, balls and pickups should use explicit passes,
batched state and reused typed arrays per `docs/ARCHITECTURE.md`.
