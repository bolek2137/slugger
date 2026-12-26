# NETWORK-001 — Authoritative session and snapshot protocol

## Goal
Implement the first two-client authoritative connection and snapshot loop.

## Scope
- Server/client handshake and version compatibility.
- Player/session identity.
- Input messages and server snapshots.
- Sequence handling and stale snapshot rejection.
- Transport adapter boundary.
- Two-client integration test.

## Non-goals
- Voice.
- Client-side gameplay prediction.
- Production matchmaking.
- Final transport selection without browser validation.

## Acceptance criteria
- [ ] Two browser clients can join the same test match.
- [ ] Server owns player state.
- [ ] Client interpolates server snapshots.
- [ ] Product version mismatch is rejected.
- [ ] Protocol compatibility identifier is checked.
- [ ] Loss/reordering tests cover state update behavior.
