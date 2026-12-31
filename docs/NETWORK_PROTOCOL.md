# Network Protocol — MVP Contract

## Principles

- Server is authoritative for all gameplay state and outcomes.
- Client sends intent/input, not trusted outcomes.
- Client never tells the server that damage has happened as an authoritative fact.
- Client may predict cosmetic effects only.
- Protocol separates replaceable state from important events.
- Protocol version/compatibility identifier is distinct from the unified product release version.

## Message categories

### Client → server
- `ClientHello`: product version, protocol compatibility identifier, client capabilities.
- `Input`: input sequence, buttons/axes, client view/server tick reference as applicable.
- `FireCommand`: unique sequence, weapon identifier, aim direction, validated view tick.
- `EventAck`: acknowledgement for reliable event delivery, if required by transport/recovery design.
- `Ping`: latency/clock synchronization probe.

### Server → client
- `ServerHello`: product version, protocol compatibility identifier, server tick/rates and match/player identifiers.
- `WorldSnapshot`: server tick, snapshot sequence, player states, pickup states and relevant match state.
- `ShotResult`: fire sequence, confirmed hit/miss, optional target ID, server tick.
- `DamageEvent`: event ID, attacker/target IDs, damage, remaining health, knockback and server tick.
- `DeathEvent`.
- `RespawnEvent`.
- `PickupEvent`.
- `MatchEvent`.
- `Pong`.

Exact serialization, numeric widths and schema format are implementation tasks. Do not treat illustrative field lists as a finalized binary encoding.

## Delivery semantics

- Movement input/state snapshots are replaceable and may use unreliable sequenced delivery.
- Fire commands must not be silently lost or duplicated. Use reliable delivery or explicit sequence/acknowledgement/retry semantics.
- Damage, death, respawn and pickup events must be reliably delivered or recoverable from authoritative snapshots/event replay.
- Avoid head-of-line blocking between high-frequency snapshots and important events where the chosen transport permits separate channels/streams.
- Never allow an old snapshot to overwrite a newer state.

## Timing and tick association (ADR-0006)

- Server simulation is authoritative and runs at fixed 120 Hz (`dt = 1/120 s`, ~8.333 ms). Simulation tick is monotonic.
- Snapshot transmission is independent of simulation (initial target 30 Hz, configurable). Do not confuse simulation tick rate with snapshot transmission rate.
- Client input transmission is independent (initial target 60 Hz, configurable).
- Every `WorldSnapshot` must carry the authoritative simulation tick it represents. Snapshot/event references (e.g. `view_tick`, `server_tick`) refer to simulation ticks.
- Protocol version 4 adds `aimYaw` to input and snapshots. It is a cosmetic camera-yaw value in radians, stored by the server and used for model facing; it is never used for hit detection.
- Clients interpolate snapshots on the authoritative simulation tick timeline with an initial 100 ms presentation buffer target (configurable). Arrival timestamps are used only for a slow clock-offset estimate, so packet jitter does not change apparent movement speed. A late next snapshot may use cosmetic velocity extrapolation capped at 75 ms; this never feeds back into gameplay. Client render FPS is independent and never drives physics.
- `ServerHello` must advertise timing/rate configuration needed by the client (simulation tick rate, snapshot rate, or equivalent).
- Input commands should carry a sequence and the client's latest known/used simulation tick reference where applicable.

## Railgun — server-authoritative hitscan

The railgun is an instantaneous beam. It is not a simulated physical slug.

Logical fire request:

```text
FireCommand {
    sequence_id
    weapon_id
    aim_direction
    view_tick
}
```

The client does not send authoritative damage, target health, knockback, ray origin or hit result.

Server procedure:
1. Deduplicate `sequence_id`; reject replayed/duplicate commands.
2. Validate player connection, active lifecycle (dead/sleeping cannot fire), selected weapon and fire eligibility.
3. Validate the server-authoritative 3-second recovery state; the railgun fires immediately when recovery has elapsed. The local shooter may render immediate predicted beam/audio feedback, but this is cosmetic and is reconciled to the authoritative `ShotResult`; it never decides hits or damage.
4. Validate aim vector (finite, normalized or safely normalized, bounded).
5. Validate `view_tick` against server-issued snapshot history, acknowledged/known view state and a bounded rewind window. Never trust arbitrary client timestamps.
6. Reconstruct historical shooter origin and target collision spheres at the validated view tick.
7. Test the ray against arena geometry and player spheres. Walls block the beam; first valid collision wins.
8. Apply 100 damage and trajectory-changing knockback to the current authoritative target state if hit.
9. Emit authoritative `ShotResult` and relevant `DamageEvent`/death events.
10. Record event/sequence IDs to prevent duplicate effects.

Use a circular history buffer of collision-relevant state. An initial rewind-window candidate is approximately 250 ms, to be measured and tuned. Keep rewind bounded. Prefer testing against temporary historical collision data; do not mutate the live simulation state and risk failing to restore it.

## Nailgun

- Server validates firing cadence (4 shots/second); cadence rejection is a gameplay outcome and must not close the WebSocket.
- Server creates and simulates authoritative projectiles from the same eye-origin/aim ray used by the railgun, with no muzzle offset. The shared weapon ray keeps both guns on the same path, including against cover.
- Both weapon types use the generic firing-time snapshot (world-space origin and normalized direction). Projectile velocity and hitscan rays are derived only from that captured state.
- Shooter movement after firing is not part of the snapshot and cannot change an existing projectile or an already-resolved hitscan shot.
- Server projectile simulation reads only the projectile's own position/velocity after spawn; player state is used only for collision tests.
- Client cosmetics use the same firing-time snapshot principle and never re-read the live camera/shooter transform after firing.
- Client cosmetic projectiles stop at cover using the same padded box semantics as the server.
- Server detects projectile collisions and applies configured damage.
- Client may render predicted cosmetic projectiles, but server projectile state determines hits.
- Nailgun hits do not change target trajectory.

## Client feedback

- Client may immediately render a provisional beam/shot visual.
- A provisional visual must not change health or authoritative game state.
- Confirmed hit marker and distinctive cracking sound are driven by server-confirmed result.
- Victim acknowledgement may support delivery diagnostics/recovery; it must never veto a valid server hit.

## Lag compensation notes

- Bouncing-ball hitboxes are spheres, simplifying historical hit tests.
- Rewind only collision-relevant state.
- Bound rewind duration and validate tick references.
- Define behavior for stale/future ticks, clock drift and missing history.
- Test latency, jitter, packet loss and malicious timestamp/sequence inputs.
- Do not add victim-client arbitration.

## Version compatibility

- Client and server product versions must match exactly for MVP.
- Client and server also compare the protocol compatibility identifier.
- Reject incompatible connections with a clear, actionable reason.
- The protocol identifier is not a separate independently released client/server product version.
