# Phase 1 Protocol and Interface Contract

Status: Accepted for Phase 1 implementation. Lead-owned; material changes require Lead coordination.

## Transport decision

Use WebSocket (RFC 6455), JSON text messages, and reliable ordered delivery for the first playable milestone.

- Chromium and Firefox both ship native WebSocket implementations.
- A single TCP listener is simpler to deploy and debug than WebTransport/QUIC.
- Ordered reliable input/snapshot delivery is acceptable for the two-player milestone; the client independently rejects stale snapshots.
- Transport code must remain behind the client/server adapter boundaries so WebTransport can be evaluated later.
- WebTransport is deferred until browser support, TLS/operational cost and measured benefit justify it.
- No voice transport is part of this protocol.

Default endpoint: `ws://127.0.0.1:10003`. The browser client may override it with `?server=ws://host:port`.

## Coordinate, units and arena

- Right-handed coordinates, +Y up, one world unit = one metre.
- Arena floor is the XZ plane at Y=0. Walls are at X=±halfExtent and Z=±halfExtent, extending to `height`.
- Defaults: `halfExtent=24`, `height=10`, `playerRadius=0.75`.
- Yaw 0 looks toward -Z; positive yaw turns toward +X. Pitch is positive upward.
- Player positions and velocities are authoritative world-space values. The client never submits either.

## Timing defaults

- Fixed simulation: 120 Hz baseline. Server snapshot broadcast: 30 Hz initial target (independent timers).
- Client input transmission: 60 Hz initial target, independent of rendering and simulation.
- Simulation and snapshot rates are server configuration sent in `ServerHello`; client components must not hard-code a second copy.
- The simulation advances in fixed 1/120 s steps. Rendering uses `requestAnimationFrame` and interpolates snapshots independently.
- Fixed-step catch-up is bounded to 8 steps and reports overruns (ADR-0006).
- Initial interpolation delay: 100 ms (tunable client constant), with stale/duplicate snapshots rejected by tick/sequence.

## Client → server messages

All messages are JSON objects with a camelCase `type` discriminator and camelCase fields. Unknown fields, unknown message types, non-finite numbers, binary frames and frames over 4096 bytes are rejected.

### ClientHello

```json
{ "type": "hello", "productVersion": "0.1.0", "protocolVersion": 4 }
```

Must be the first message and arrive within 5 seconds. Product version must exactly equal root `VERSION`; protocol version must equal 4. Rejection is an `error` message followed by close.

### Input

```json
{ "type": "input", "sequence": 1, "moveX": 0.0, "moveZ": -1.0, "jump": false, "aimYaw": 0.0 }
```

- `sequence` is a positive safe integer, strictly increasing per session.
- `moveX`/`moveZ` are world-space movement intentions in [-1,1], combined magnitude <= 1 (small epsilon allowed).
- W at yaw 0 produces `moveZ=-1`; D produces `moveX=1`.
- `aimYaw` is the camera yaw in radians (0 looks toward -Z; positive turns toward +X). It is cosmetic, synchronized for model facing, and never used for hit detection. Non-finite values are ignored.
- The latest accepted input remains active until replaced. Releasing keys sends neutral input; it does not stop momentum.
- Duplicate/stale sequences and malformed ranges are rejected without changing authoritative state. A malformed envelope may close the connection.
- No coordinates, velocity, timestamps or player ID are accepted from the client.

### Ping

```json
{ "type": "ping", "nonce": 42 }
```

Server replies with `pong`, preserving the safe-integer nonce.

## Server → client messages

### ServerHello

```json
{
  "type": "hello",
  "productVersion": "0.1.0",
  "protocolVersion": 4,
  "playerId": 1,
  "tickRate": 120,
  "snapshotRate": 30,
  "arena": { "halfExtent": 24, "height": 10, "playerRadius": 0.75 },
  "serverTick": 0
}
```

### WorldSnapshot

```json
{
  "type": "snapshot",
  "serverTick": 120,
  "snapshotSequence": 60,
  "players": [
    {
      "playerId": 1,
      "position": { "x": 1.0, "y": 2.0, "z": -3.0 },
      "velocity": { "x": 0.5, "y": 1.2, "z": -4.0 },
      "lifecycle": "active",
      "lastInputSequence": 42,
      "aimYaw": 0.0
    }
  ]
}
```

- Sent at the configured snapshot rate and on a consistent tick cadence.
- Players are sorted by ascending ID. Snapshot sequence and tick strictly increase.
- A client must ignore a snapshot whose tick or sequence is not newer than the last accepted one.
- Absence from a newer snapshot means the player left. `playerLeft` is also emitted for prompt cleanup.
- `lastInputSequence` acknowledges the latest input applied to that player; it is informational in Phase 1 (no prediction).

### PlayerJoined / PlayerLeft

```json
{"type":"playerJoined","playerId":2,"serverTick":61}
{"type":"playerLeft","playerId":2,"serverTick":300}
```

These events improve lifecycle responsiveness; snapshots remain the recoverable source of truth.

### Pong / Error

```json
{"type":"pong","nonce":42,"serverTick":120}
{"type":"error","code":"stale_input","message":"input sequence is not newer"}
```

Error codes are stable snake_case strings. Human-readable messages are diagnostic only.

## Lifecycle and limits

- Server assigns unique positive session IDs; no two-player limit exists.
- Origin validation accepts local development origins and configured production origins; empty origin is accepted for non-browser test clients.
- Disconnect removes the session and player immediately. Reconnect creates a new identity; Phase 1 does not resume sessions.
- Broadcast channels are bounded. Slow clients may skip obsolete snapshots but must never receive an older snapshot after a newer one.
- The server validates message size, shape, version, identity, sequence and input ranges.

## Interpolation contract

`SnapshotInterpolator` receives accepted snapshots plus a local monotonic receive timestamp. It:

1. Rejects stale/duplicate snapshots.
2. Keeps a bounded buffer (default 32) and a 100 ms presentation delay.
3. Linearly interpolates positions between snapshots bracketing render time.
4. Uses the oldest/newest sample at buffer edges (no unbounded extrapolation).
5. Drops departed players and handles newly joined players without requiring a fixed player count.
6. Exposes a reusable sample array to avoid per-frame renderer allocations.

## Renderer contract

The renderer receives `RenderFrame` values from the game client integration layer. It does not import WebSocket, JSON protocol, Rust, or simulation code. The game client owns input collection and presentation. The renderer owns WebGL resources, static arena geometry, camera matrices, player instancing and draw diagnostics.

See `client/src/game/contract.ts` and `server/src/game_contract.rs` for binding type/API definitions.
