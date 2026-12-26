# ADR-0005: Server-authoritative hitscan railgun with bounded lag compensation

- Status: Accepted
- Date: 2026-12-26

## Decision
Railgun is an instantaneous hitscan beam. Client sends fire intent, aim direction and a server-validatable view tick. Server validates charge and fire eligibility, performs historical ray/sphere collision against bounded historical state, applies 100 damage and knockback, then broadcasts authoritative results.

Victim acknowledgement may support delivery diagnostics/recovery but cannot veto a valid hit.

## Consequences
- Server stores a bounded circular history of collision-relevant player state.
- Initial rewind window candidate: approximately 250 ms, subject to measurement and tuning.
- Client can predict beam visuals, not hit/damage.
- Arena walls block the beam; first valid intersection wins.
- No physical railgun slug simulation.
