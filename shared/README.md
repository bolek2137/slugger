# Shared Definitions

This directory contains definitions consumed by both the browser client and the authoritative server.

## Current baseline

- **Product version:** root [`VERSION`](../VERSION) is the sole source of truth. Both `client/vite.config.ts` and `server/build.rs` validate and inject it at build time; `scripts/check_version.py --built` verifies parity between the built artifacts.
- **Phase 1 protocol:** [`protocol/PHASE1.md`](protocol/PHASE1.md) defines the WebSocket transport, exact messages, timing, validation and lifecycle rules. Browser and server bindings live in `client/src/game/contract.ts` and `server/src/game_contract.rs`.

Gameplay implementation stays out of this directory. There is no shared TypeScript/Rust simulation or WASM simulation in Phase 1.
