# NETWORK-001 — Authoritative session and snapshot protocol

## Goal
Implement the first two-client authoritative connection and snapshot loop.

## Scope
- Server/client handshake and version compatibility.
- Player/session identity.
- Input messages and server snapshots.
- Sequence handling and stale snapshot rejection.
- Transport adapter boundary.
- Snapshot/input timing: simulation 120 Hz baseline, snapshot send 30 Hz initial target, client input send 60 Hz initial target (all configurable, decoupled).
- Snapshot-to-simulation-tick association and interpolation support.
- Two-client integration test.

## Non-goals
- Voice.
- Client-side gameplay prediction.
- Production matchmaking.
- Final transport selection without browser validation.

## Dependencies
BOOTSTRAP-001, SIMULATION-001 timing/contracts (ADR-0006), protocol docs.

## Interfaces and assumptions
- Server simulation tick rate is 120 Hz fixed baseline; simulation owns ticks. Network does not drive physics.
- Snapshots carry authoritative simulation tick and are scheduled independently (initial 30 Hz).
- Client sends inputs at configurable rate (initial 60 Hz) with sequence/tick references as defined by protocol.
- Client interpolates snapshots using simulation tick info and 100 ms initial buffer target (configurable).

## Acceptance criteria
- [ ] Two browser clients can join the same test match.
- [ ] Server owns player state.
- [ ] Client interpolates server snapshots using simulation tick information.
- [ ] Snapshot schedule is independent of simulation tick rate (30 Hz default, configurable).
- [ ] Product version mismatch is rejected.
- [ ] Protocol compatibility identifier is checked.
- [ ] Loss/reordering tests cover state update behavior and stale-snapshot rejection.
- [ ] Snapshot/tick association is explicit in protocol/messages.

## Required tests
- Integration test for two-client join/snapshot flow.
- Sequence/stale-snapshot rejection tests.
- Snapshot scheduling independence from 120 Hz simulation (configurable rate).
- Input/snapshot tick association tests.
- `./scripts/check.sh` passes.

## Documentation requirements
- Update `docs/NETWORK_PROTOCOL.md`, `docs/ARCHITECTURE.md` (if needed), and `docs/TESTING.md` with actual commands/procedures.

## Handover
Use the format in `docs/AGENT_WORKFLOW.md`.
