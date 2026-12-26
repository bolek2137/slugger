# NETWORK-001 — Multiplayer Foundation

## Goal

Connect multiple browser clients to the authoritative simulation over WebSocket, synchronize input/snapshots and provide smooth client interpolation.

## Context

Binding contracts: `shared/protocol/PHASE1.md`, `client/src/game/contract.ts`, `server/src/game_contract.rs`, `docs/NETWORK_PROTOCOL.md`, `docs/ARCHITECTURE.md`, ADR-0002.

## Scope

- Server WebSocket listener, origin/size/handshake validation, sessions and cleanup.
- Version/protocol negotiation and unique player IDs.
- Validated sequenced movement input into `Simulation`.
- Fixed-rate world loop and bounded snapshot broadcast.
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
- Server config: defaults `127.0.0.1:7777`, 60 Hz simulation, 30 Hz snapshots. Support `SLUGGER_LISTEN` and `--listen ADDR`; retain `--version`.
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
- [ ] Interpolation smooths ordinary jitter and handles joins/leaves without fixed-count assumptions.
- [ ] Product version and protocol mismatch paths are tested.
- [ ] No client-supplied position/velocity exists in the protocol.
- [ ] Client and server remain independent of rendering code.

## Required tests

- Protocol encode/decode and malformed/unknown/oversized message rejection.
- Handshake/version/protocol compatibility.
- Input range, sequence, duplicate/stale behavior.
- Snapshot serialization and stale snapshot rejection.
- Interpolation bracket, jitter, buffer bounds, join/leave and no-extrapolation edges.
- Two-client WebSocket integration: join, movement, input, snapshot visibility, disconnect.
- Ping/pong and listener shutdown/error paths where practical.

## Documentation

Update owned client network/input READMEs and server notices. Propose canonical `docs/NETWORK_PROTOCOL.md`/`docs/TESTING.md` updates in handover; Lead owns shared docs.

## Handover

Use the format in `docs/AGENT_WORKFLOW.md`, including base/final commits, exact commands and actual results.