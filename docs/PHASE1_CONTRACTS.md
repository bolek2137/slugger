# Phase 1 Shared Interface Contracts

Binding definitions live in:

- `shared/protocol/PHASE1.md` — transport, messages, timing, interpolation and lifecycle.
- `client/src/game/contract.ts` — TypeScript game/renderer/network interfaces.
- `server/src/game_contract.rs` — Rust simulation/domain interfaces.

## Stable boundaries

- Simulation owns player state and fixed 120 Hz physics. Runtime catch-up uses `FixedStepAccumulator` with an 8-step bound and overrun counters.
- Server runtime owns sessions and calls the simulation through its public API.
- Network transports input intentions and authoritative snapshots only.
- Client network code owns protocol handling and interpolation.
- Renderer consumes `RenderFrame`; it has no network/protocol/simulation imports.
- No shared TypeScript/Rust gameplay implementation and no WASM simulation in Phase 1.

See ADR-0002, ADR-0006 (timing) and ADR-0007 (transport) for the governing decisions.