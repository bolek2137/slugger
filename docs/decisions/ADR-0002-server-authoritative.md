# ADR-0002: Server-authoritative gameplay, no client prediction in MVP

- Status: Accepted
- Date: 2026-12-26

## Decision
The server owns gameplay state and outcomes. The browser interpolates server snapshots. No client-side gameplay prediction in MVP. Cosmetic shot/beam effects may be predicted locally.

## Rationale
Reduce implementation complexity and avoid divergent client/server simulation. Measure perceived latency before considering prediction.

## Consequences
- Server tick/snapshot design and interpolation quality are important.
- Add prediction only if measurements and playtesting show it is necessary.
