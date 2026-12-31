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
- Capture input and send input/fire commands (initial input send target: 60 Hz, configurable).
- Render the arena and players at browser-available frame rate (independent, ideally 60+ FPS); rendering never drives gameplay physics.
- Interpolate remote and local authoritative snapshots using simulation tick information (initial interpolation buffer target: 100 ms, configurable).
- Predict cosmetic-only effects (beam, muzzle/shot visuals, provisional feedback).
- Display confirmed hit/damage/death/respawn events.
- Never decide authoritative hit, damage, health or knockback.

### Server
- Own player positions, velocities, health, weapon state, match state and pickups.
- Run a fixed-timestep authoritative simulation at 120 Hz baseline (`1/120 s`); maintain monotonic simulation ticks.
- Validate inputs, weapon timing and shot requests.
- Perform authoritative collision and damage.
- Maintain bounded history for railgun lag compensation.
- Broadcast snapshots (initial target 30 Hz, independent of simulation tick rate) and authoritative events; associate snapshots with simulation ticks.

### Shared
- Protocol schema, message definitions, constants with agreed units, version identifiers and test fixtures.
- Avoid sharing gameplay implementation between Rust and TypeScript in the MVP.

## Implementation language and process ownership

| Responsibility | Required implementation |
| --- | --- |
| Authoritative game server | Rust binary under `server/`, using Tokio |
| Simulation, movement, collision, player/match state | Rust only, under `server/src/sim/` and related server modules |
| Server networking, sessions, input validation, snapshots | Rust only, under `server/src/network/` and `server/src/protocol.rs` |
| Browser input collection, rendering, interpolation | TypeScript under `client/src/` |
| Browser WebSocket transport | TypeScript under `client/src/network/` |
| Protocol definitions | Versioned schema/contract docs and matching Rust/TypeScript DTOs; no shared gameplay implementation |

There must be exactly one authoritative game server. A Node.js/TypeScript game server, TypeScript authoritative simulation, server-side gameplay in browser code, shared WASM simulation, or cross-language simulation dependency is prohibited. TypeScript under `client/` is browser code even when a module is named `network` or `simulation`; Vite/Node-based build/test tooling does not make it a runtime server.

## Simulation policy

- Server-authoritative from the first playable build (ADR-0002).
- No client-side gameplay prediction in MVP.
- Client interpolates received snapshots. Client may extrapolate visuals only if explicitly bounded and never treats extrapolation as authoritative.
- Use a fixed simulation timestep: **120 Hz baseline** (`dt = 1/120 s`, ~8.333 ms), per ADR-0006. The 120 Hz simulation rate is the agreed baseline; keep it configurable (constant/config), not scattered as hard-coded literals.
- Physics timestep is never derived from variable frame time or render delta.
- Simulation ticks are monotonic and independent of rendering and network send/receive frequency.
- Bound catch-up to `max_catch_up_steps` (initial 8). Detect and report tick overruns; do not silently skip simulation time or advance physics with a large variable timestep.
- Use deterministic/reproducible tests for simulation rules wherever practical.
- Keep simulation independent of rendering and transport. See `docs/SIMULATION.md`.

## Weapon firing-time snapshot

Every weapon uses one generic firing-time contract, regardless of whether it is hitscan, a simulated projectile, or a future weapon type:

- A firing event captures an immutable world-space origin and normalized direction once.
- Projectile spawn state is copied from that snapshot. Simulation then integrates only the projectile's own position and velocity; player state is used for collision tests, never trajectory updates.
- Hitscan resolution uses the same snapshot type at the firing event. The railgun remains hitscan and is not converted into a projectile.
- Shooter translation, jumping, acceleration, rotation, and camera movement after capture cannot alter the shot.
- Shooter velocity is not part of the current contract. A future weapon that genuinely needs velocity-based mechanics must define an explicit, documented extension rather than silently inheriting it.
- Client cosmetic projectiles and beams copy the same snapshot semantics and never re-read the live camera or shooter transform after firing.

Implementation: server `sim/weapon_path.rs` (`FiringSnapshot`), `sim/projectile.rs` (`spawn_from_snapshot`), and `sim/railgun.rs` (`fire_with_snapshot`); client `game/firing.ts` (`captureFiringSnapshot`). Client tuning values live in `client/src/config.ts`; authoritative gameplay tuning remains in Rust simulation config/constants.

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

### Camera policy

- The third-person camera follows the player smoothly using exponential blending, independent of the simulation tick rate.
- The camera follows the player vertically during the 3.2 m jump and descent, without clipping into arena geometry.
- Camera position is clamped to the arena bounds (half-extent minus player radius margin on X/Z, floor to ceiling minus margin on Y).
- Camera smoothing is tuned for fast vertical movement so landing does not produce excessive oscillation.
- Camera yaw/pitch is driven by mouse look (pointer lock) and matches the aim direction used for firing.

## Networking policy

- Logical protocol separates replaceable state updates from important events.
- Movement inputs/snapshots may use unreliable sequenced delivery when the selected transport supports it.
- Important gameplay events require reliable delivery or explicit acknowledgement/recovery.
- Keep transport behind a small adapter. Do not entangle gameplay with WebSocket/WebTransport APIs.
- Transport choice and fallback policy must be verified against Chromium and Firefox before final implementation.
- Game networking and future voice transport remain independent.
- Do not confuse simulation tick rate with snapshot transmission rate.

### Timing baseline (ADR-0006)

| Parameter | Initial value | Notes |
| --- | ---: | --- |
| Server simulation | 120 Hz | Agreed baseline; configurable |
| Physics timestep | 8.333 ms | Fixed `1/120 s` |
| Network snapshots | 30 Hz | Tunable, independent of simulation |
| Client input transmission | 60 Hz | Tunable, independent of render/simulation |
| Client rendering | Independent, ideally 60+ FPS | Browser frame rate; never drives physics |
| Interpolation buffer | 100 ms initial target | Tunable |
| Maximum catch-up steps | 8 | Bounded; overruns detected/reported |

Snapshots are associated with authoritative simulation ticks. Snapshot scheduling is independent of simulation updates. Clients interpolate using simulation tick information.

## Release/version policy

- One product version for client and server.
- Root `VERSION` is the single source of truth.
- Both artifacts are built and released together, even if only one component changed.
- Protocol compatibility identifier is distinct from product version.

## Audio policy

- All sound is cosmetic and synthesised with the Web Audio API (oscillators and noise); no external audio assets.
- The `AudioContext` is created lazily and resumed on first use, since browsers require a user gesture before audio can play.
- Audio feedback reflects only server-confirmed events (`ShotResult`, `DamageEvent`, `DeathEvent`, `RespawnEvent`, `PickupEvent`); the client never decides authoritative outcomes.
- A server-confirmed headshot (`DamageEvent.hitLocation === 'head'`) plays a bone-crunch sound: a low, rapidly descending oscillator sweep layered with a short noise burst, at moderate volume and pitch so it is impactful but not painful.
- The headshot sound plays on any authoritative headshot (railgun kill or nailgun wound), never on body hits (`hitLocation === 'body'`) and never on client-side prediction.
- Volume and pitch are kept reasonable and deterministic; multiple rapid headshots may overlap/retrigger safely.
