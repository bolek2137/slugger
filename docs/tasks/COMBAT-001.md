# COMBAT-001 — Server-authoritative weapons

## Goal
Implement the MVP railgun and nailgun according to GAME_RULES.md and NETWORK_PROTOCOL.md.

## Scope
- Server-controlled railgun charge (2 seconds).
- Instantaneous railgun hitscan with bounded lag compensation.
- Wall occlusion and first-intersection rule.
- Exactly 100 railgun damage and trajectory disruption.
- Nailgun cadence of 4 shots/second and server projectile simulation.
- Damage/shot event delivery and duplicate command protection.
- Client cosmetic feedback hooks.

## Open dependencies
- Nailgun damage, projectile speed/lifetime/range.
- Railgun charge input semantics.
These must be settled and documented before the corresponding behavior is finalized.

## Acceptance criteria
- [ ] Client cannot authoritatively claim a hit or damage.
- [ ] Server validates charge and cadence.
- [ ] Historical view tick is bounded and validated.
- [ ] Duplicate fire commands cannot apply damage twice.
- [ ] Victim acknowledgement cannot veto a hit.
- [ ] Tests cover hits, misses, wall obstruction and latency-window boundaries.
