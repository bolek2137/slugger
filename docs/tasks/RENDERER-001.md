# RENDERER-001 — Arena Rendering

## Goal

Render the Phase 1 enclosed arena and any number of server-supplied player spheres using the existing TypeScript/Vite/WebGL2/regl foundation.

## Language boundary

This is browser-only TypeScript. It renders supplied presentation state and never runs gameplay simulation, collision, authoritative state or a server listener.

## Context

Binding interfaces: `shared/protocol/PHASE1.md`, `client/src/game/contract.ts` (Lead-owned), `docs/RENDERER.md`, `docs/ARCHITECTURE.md`, ADR-0001 and ADR-0006 (render/simulation timing boundary).

## Scope

- Static square floor and four enclosing walls with distinguishable materials/colors.
- Reusable static geometry, sphere mesh, GPU buffers and instance buffers.
- Instanced player spheres with stable per-ID colors and local/remote distinction.
- Mouse-controlled camera with yaw/pitch, FOV and resize handling.
- `createGameRenderer` implementing `GameRenderer` and `createCameraController` implementing `CameraController`.
- Browser/display-driven render loop independent of the 120 Hz server simulation and 30 Hz snapshots.
- Simple directional/ambient lighting, no expensive effects.
- Renderer diagnostics: draw calls, instance count, frame CPU time.

## Non-goals

- Gameplay physics, networking, interpolation, input transmission.
- Weapons, health, pickups, audio, shadows, post-processing, platforms, multiple maps.
- Modifying Lead-owned shared contracts.

## Owner

Renderer agent.

## Base commit

`work/phase-1-integration` contract commit recorded by the Lead at worktree creation.

## Worktree / branch

`/home/aiagent/slugger-renderer` / `work/renderer-001-arena`

## Dependencies

- Accepted local bootstrap validation baseline.
- Lead-owned client contract.

## Owned files

- `client/src/renderer/**`
- `client/src/renderer/README.md`

No other files. Do not edit `client/src/main.ts`, network, input, simulation, manifests or shared contracts.

## Interfaces and assumptions

- Export `createGameRenderer(canvas: HTMLCanvasElement): GameRenderer` from `client/src/renderer/index.ts`.
- Export `createCameraController(canvas: HTMLCanvasElement): CameraController` from the same entry point.
- `render(frame)` consumes only `RenderFrame`; positions come from the caller.
- Keep camera/math helpers exported and deterministic for tests.
- Preserve existing bootstrap exports/tests (`formatInitError`, version diagnostic behavior). Add the game renderer alongside the diagnostic path rather than deleting bootstrap coverage.
- Camera forward at yaw 0 is -Z; positive pitch looks up; pointer lock is requested by a canvas click and mouse movement only affects look while locked.
- Static geometry is created once. Hot render path must reuse typed arrays and avoid creating meshes/shaders/buffers per frame.

## Acceptance criteria

- [ ] Arena floor/walls and multiple spheres render in a browser through the integrated client.
- [ ] Player color is stable per player ID and all players can be represented without fixed-count assumptions.
- [ ] Camera orientation and resize produce valid finite matrices.
- [ ] Renderer has no dependency on network/protocol/simulation modules.
- [ ] Renderer is browser-only and never hosts a server or decides authoritative state.
- [ ] Render cadence is driven by browser animation frames, never a fixed simulation/snapshot timer.
- [ ] Static geometry is not re-uploaded each frame; players use instancing where appropriate.
- [ ] No obvious per-frame allocation churn in renderer hot paths.
- [ ] Chromium and Firefox verification performed by Lead integration; report environment limitations honestly.

## Required tests

- Arena geometry dimensions/coordinate convention.
- Camera matrix/orientation/FOV/resize behavior.
- Stable color and snapshot-to-instance transformation helpers.
- Renderer initialization error paths that can be tested without a browser GPU.
- Existing bootstrap tests remain passing.

## Documentation

Update `client/src/renderer/README.md` with actual structure, controls, exports and verification limitations. Propose canonical docs updates in handover; Lead owns shared docs.

## Handover

Use the format in `docs/AGENT_WORKFLOW.md`, including base/final commits, exact commands and actual results.