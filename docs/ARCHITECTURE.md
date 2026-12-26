# Architecture

## High-level shape

The project is a small monorepo with a browser client, authoritative server, shared protocol definitions, tests and operational documentation.

```text
Browser
  Input / HUD / Audio / Renderer
              |
       Network adapter
              |
       Authoritative server
              |
       Match / simulation
       Physics / combat / pickups
```

## Responsibilities

### Browser client
- Capture input and send input/fire commands.
- Render the arena and players.
- Interpolate remote and local authoritative snapshots.
- Predict cosmetic-only effects (beam, muzzle/shot visuals, provisional feedback).
- Display confirmed hit/damage/death/respawn events.
- Never decide authoritative hit, damage, health or knockback.

### Server
- Own player positions, velocities, health, weapon state, match state and pickups.
- Run a fixed-timestep simulation.
- Validate inputs, weapon timing and shot requests.
- Perform authoritative collision and damage.
- Maintain bounded history for railgun lag compensation.
- Broadcast snapshots and authoritative events.

### Shared
- Protocol schema, message definitions, constants with agreed units, version identifiers and test fixtures.
- Avoid sharing gameplay implementation between Rust and TypeScript in the MVP.

## Simulation policy

- Server-authoritative from the first playable build.
- No client-side gameplay prediction in MVP.
- Client interpolates received snapshots. Client may extrapolate visuals only if explicitly bounded and never treats extrapolation as authoritative.
- Use a fixed simulation timestep. Initial tick rate is a tunable engineering choice; benchmark and document the selected value before treating it as final.
- Use deterministic/reproducible tests for simulation rules wherever practical.
- Keep simulation independent of rendering and transport.

## Renderer policy

- WebGL 2 API.
- `regl` is the selected initial renderer abstraction.
- GLSL ES 3.00 shaders where supported by the chosen WebGL 2 setup.
- No scene graph or full game engine.
- Static arena geometry should be uploaded once.
- Dynamic balls and pickups should use instancing where beneficial.
- Reuse typed arrays, buffers and scratch data; avoid per-frame allocations.
- Batch by material/state and minimize draw calls/state changes.
- Keep a simple render queue and explicit passes.
- One simple directional light, ambient contribution and at most one shadow map for MVP; use baked/vertex colors where practical.
- Do not implement BSP/PVS for the single-room MVP. Add spatial structures only when profiling and map complexity justify them.
- Renderer must work in Chromium and Firefox.

## Networking policy

- Logical protocol separates replaceable state updates from important events.
- Movement inputs/snapshots may use unreliable sequenced delivery when the selected transport supports it.
- Important gameplay events require reliable delivery or explicit acknowledgement/recovery.
- Keep transport behind a small adapter. Do not entangle gameplay with WebSocket/WebTransport APIs.
- Transport choice and fallback policy must be verified against Chromium and Firefox before final implementation.
- Game networking and future voice transport remain independent.

## Release/version policy

- One product version for client and server.
- Root `VERSION` is the single source of truth.
- Both artifacts are built and released together, even if only one component changed.
- Protocol compatibility identifier is distinct from product version.
