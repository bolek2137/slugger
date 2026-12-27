# NETWORK-001 — Multiplayer Foundation

## Goal

Connect multiple browser clients to the authoritative simulation over WebSocket, synchronize input/snapshots and provide smooth client interpolation.

## Context

Binding contracts: `shared/protocol/PHASE1.md`, `client/src/game/contract.ts`, `server/src/game_contract.rs`, `docs/NETWORK_PROTOCOL.md`, `docs/ARCHITECTURE.md`, `docs/SIMULATION.md`, ADR-0002, ADR-0006 and ADR-0007.

## Language boundary

The only authoritative server is the Rust/Tokio binary under `server/`. Server networking, sessions, input validation and snapshot generation must be Rust under `server/src/network/` and `server/src/protocol.rs`. TypeScript under `client/src/network/` and `client/src/input/` is browser-only: it may open browser WebSockets, collect input and interpolate snapshots, but must not host a listener, own authoritative state, or run gameplay simulation. Do not introduce a Node.js server, TypeScript authoritative logic, WASM simulation, or cross-language simulation dependency.

## Scope

- Server WebSocket listener, origin/size/handshake validation, sessions and cleanup.
- Version/protocol negotiation and unique player IDs.
- Validated sequenced movement input into `Simulation`.
- Fixed-rate world loop and bounded snapshot broadcast, with independent simulation/snapshot timers.
- 120 Hz simulation baseline, 30 Hz snapshot target, 60 Hz client input target; all configurable.
- Join/leave events, ping/pong, disconnect handling.
- Browser WebSocket adapter and `MultiplayerClient` implementation.
- Snapshot buffering/interpolation implementing `SnapshotInterpolator`.
- Real multi-client transport integration tests.

## Non-goals

- Voice, matchmaking, WebTransport implementation, TLS/production deployment.
- Client-side prediction or client-supplied positions/velocities.
- Weapons/health/combat.
- Editing renderer or simulation internals.

## Owner

Networking agent.

## Base commit

`work/phase-1-integration` contract commit recorded by the Lead at worktree creation.

## Worktree / branch

`/home/aiagent/slugger-network` / `work/network-001-multiplayer`

## Dependencies

- Accepted local bootstrap baseline.
- Lead-owned protocol and client/server contracts.
- Simulation public API (integrate against `SimulationApi`; do not duplicate physics).

## Owned files

Client:

- `client/src/network/**`
- `client/src/input/**`

Server/runtime:

- `server/src/network/**`
- `server/src/protocol.rs`
- `server/src/lib.rs`
- `server/src/main.rs`
- `server/Cargo.toml`, `server/Cargo.lock`, `server/NOTICE.md`
- `server/tests/network_*.rs`, `server/tests/multiplayer_*.rs`

Do not edit `server/src/game_contract.rs`, `server/src/sim/**`, `client/src/game/contract.ts`, `client/src/renderer/**` or `client/src/main.ts`.

## Interfaces and assumptions

- Export `createMultiplayerClient(): MultiplayerClient` from `client/src/network/index.ts`.
- Export `createSnapshotInterpolator(options?): SnapshotInterpolator` from the same entry point.
- The client sends world-space input only. It owns sequence increment and reconnect-as-new-identity behavior; no session resume is required.
- Server config: defaults `127.0.0.1:10003`, 120 Hz simulation, 30 Hz snapshots, 60 Hz client input transmission. Port configured via `server/server.cfg` (`listen = HOST:PORT`), `SLUGGER_LISTEN` environment variable, or `--listen ADDR` CLI flag (CLI > env > config file > default); retain `--version`.
- Use `FixedStepAccumulator` for catch-up (max 8) and report overruns; snapshot scheduling must use a separate timer/cadence, not every simulation tick.
- World/simulation should be owned by one task and receive session/input/disconnect commands through bounded channels; use bounded broadcast for outbound snapshots.
- Preserve server-authoritative state: input messages never carry position/velocity.
- Use camelCase JSON exactly matching the contract, `#[serde(deny_unknown_fields)]` on inbound DTOs, and explicit bounds checks.
- Implement ping/pong and stable error codes. Record dependency licenses/versions in `server/NOTICE.md`.
- Unit tests must be deterministic and must not depend on external network services.

## Acceptance criteria

- [ ] Two or more real WebSocket clients receive unique identities in one arena.
- [ ] Input is validated, sequenced and applied to authoritative simulation.
- [ ] Snapshots contain tick, sequence, player IDs, positions, velocities and lifecycle.
- [ ] Stale/malformed input cannot change state; client snapshots reject reordering/duplication.
- [ ] Disconnect removes player and releases per-session resources.
- [ ] Snapshots carry authoritative simulation ticks and use an independent configurable schedule (30 Hz default).
- [ ] Fixed-step catch-up is bounded with observable overruns; client input transmission targets 60 Hz.
- [ ] Interpolation smooths ordinary jitter and handles joins/leaves without fixed-count assumptions.
- [ ] Product version and protocol mismatch paths are tested.
- [ ] No client-supplied position/velocity exists in the protocol.
- [ ] Client and server remain independent of rendering code.
- [ ] The authoritative server is the Rust/Tokio binary; no Node.js/TypeScript server or authoritative TypeScript game logic exists.

## Required tests

- Protocol encode/decode and malformed/unknown/oversized message rejection.
- Handshake/version/protocol compatibility.
- Input range, sequence, duplicate/stale behavior.
- Snapshot serialization and stale snapshot rejection.
- Snapshot scheduling independence from 120 Hz simulation and fixed-step catch-up/overrun reporting.
- Input rate throttling (60 Hz target) and input/snapshot tick association.
- Interpolation bracket, jitter, buffer bounds, join/leave and no-extrapolation edges.
- Two-client WebSocket integration: join, movement, input, snapshot visibility, disconnect.
- Ping/pong and listener shutdown/error paths where practical.

## Documentation

Update owned client network/input READMEs and server notices. Propose canonical `docs/NETWORK_PROTOCOL.md`/`docs/TESTING.md` updates in handover; Lead owns shared docs.

## Handover

Use the format in `docs/AGENT_WORKFLOW.md`, including base/final commits, exact commands and actual results.