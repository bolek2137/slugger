# Testing Policy

## Rule

A task is not complete until its applicable tests have been run and results reported. Never claim a test passed unless it was actually executed.

Exact commands are added during the bootstrap task and must match the real repository scripts.

## Test levels

1. Unit: isolated functions, calculations and state transitions.
2. Simulation: headless fixed-tick gameplay tests.
3. Integration: subsystem and server/client protocol behavior.
4. Regression: previously working behavior after integration.
5. Browser: Chromium and Firefox.
6. Multiplayer: at least two clients connected to one match.
7. Network impairment: latency, jitter, packet loss, reordering and reconnect.
8. Performance: frame time, memory, CPU, server tick health and bandwidth.
9. Release: production artifacts deployed to staging and tested.

## MVP gameplay regression cases

- Ball bounces against all arena walls.
- Player retains momentum and cannot voluntarily stop bouncing.
- WASD changes trajectory within configured limits.
- Railgun cannot fire before server-validated 2-second charge completes.
- Railgun is instantaneous hitscan.
- Railgun does exactly 100 damage.
- Railgun historical hit test respects bounded rewind.
- Arena walls block railgun beam.
- First valid intersection wins.
- Railgun hit applies configured trajectory disruption.
- Nailgun fires at no more than 4 shots per second.
- Nailgun projectile collision is server-authoritative.
- Nailgun hit does not change target trajectory.
- Health never exceeds 100.
- Pickup restores exactly 1 HP.
- Death triggers automatic respawn at a valid spawn point with 100 HP.
- Duplicate/replayed fire commands cannot apply damage twice.
- Client cannot invent target, damage, health or knockback.
- Missing victim acknowledgement cannot veto damage.
- Client/server version mismatch is rejected clearly.
- Voice service absence does not affect game networking.

## Renderer checks

- Chromium and Firefox render the same basic scene.
- No unbounded per-frame allocations in hot paths.
- Instancing/batching works for repeated objects.
- Context loss/error behavior is handled.
- Capture baseline frame-time and draw-call measurements.

## Network checks

Test with representative latency, jitter, packet loss, duplicate and reordered packets. Include stale/future view ticks, duplicate sequence IDs and malformed aim vectors.

## Performance reporting

Every benchmark report includes:
- Commit and product version
- Browser and version
- OS/GPU
- Resolution and scene/player count
- Test duration
- Median and high-percentile frame time
- Draw calls
- Memory/CPU observations
- Network conditions and server tick statistics where relevant

## Failure policy

A failing required check blocks integration/release. Fix the cause; do not delete or weaken the test to obtain a pass.
