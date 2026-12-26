# SLUGGER

A lean, browser-based multiplayer arena shooter built around momentum, bouncing movement, prediction and precision aiming.

**Working URL:** `https://blaze.pl/slugger`  
**Initial product version:** `0.1.0`  
**License:** GNU AGPL-3.0-or-later for original project code, unless a file explicitly states otherwise.

## Project principles

- Own the game loop, simulation, renderer, protocol and gameplay.
- Use WebGL 2 with `regl` as the initial rendering foundation.
- Keep the visual style simple, geometric and cartoon-like.
- Optimize deliberately: batch work, reuse memory, minimize state changes and measure performance.
- The server is authoritative. No client-side gameplay prediction in the MVP.
- Client-side cosmetic prediction is allowed; clients never decide damage.
- Client and server are one product and always share one release version.
- Agents work autonomously within documented boundaries.

## Start here

1. Read [`AGENTS.md`](AGENTS.md).
2. Read [`docs/PROJECT.md`](docs/PROJECT.md).
3. Read [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md).
4. Read the relevant task file and subsystem documentation before implementation.

The repository is intentionally a documentation-first scaffold. Toolchain-specific commands must be added when the implementation stack is bootstrapped; do not invent commands and report them as working.
