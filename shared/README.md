# Shared Definitions

This directory is reserved for definitions consumed by both the browser client and the authoritative server.

## Current baseline (BOOTSTRAP-001)

- **Product version:** root [`VERSION`](../VERSION) is the sole source of truth. Both `client/vite.config.ts` and `server/build.rs` validate and inject it at build time; `scripts/check_version.py --built` verifies parity between the built artifacts.
- **Protocol schema:** not yet defined. The networking task will place versioned message/protocol schemas under `shared/protocol/` along with their validation approach. Per `docs/ARCHITECTURE.md`, the protocol compatibility identifier is distinct from the product version.

Do not introduce gameplay implementation or a final transport in this directory.
