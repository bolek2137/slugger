# PROJECTILE-001 — Server-Authoritative Projectile System with Swept Collision

## Goal

Extend the existing nailgun projectile system with swept collision (segment-vs-hitbox intersection between ticks, preventing fast projectiles from tunneling through thin hitboxes) and head/body hitbox differentiation for damage. All projectile simulation remains server-authoritative; client never decides hits.

## Context

Binding contracts: `client/src/game/contract.ts` (PROTOCOL_VERSION=2), `server/src/game_contract.rs` (WeaponId, FireCommand, ShotResult, DamageEvent, ProjectileState), `docs/GAME_RULES.md`, `docs/ARCHITECTURE.md`, ADR-0002 (server-authoritative), ADR-0006 (fixed 120 Hz tick).

Existing on `main`:
- `server/src/sim/projectile.rs` — basic per-tick position-based sphere collision projectile system
- `server/src/sim/nailgun.rs` — per-player 4 shots/second cadence limiter
- `server/src/sim/constants.rs` — projectile tuning constants

Gaps to fill:
- Swept collision: check the segment between previous and current position for hitbox intersection (not just point-in-sphere per tick)
- Head/body hitbox differentiation: projectile hits must report which hitbox was struck (head vs body) so DamageEvent carries hit_location
- Damage differentiation: railgun headshot = instant kill (100 HP regardless of current health); nailgun headshot = 30 HP, body = 5 HP
- Network messages: projectile spawn/impact events for client rendering (if not already covered by NETWORK-002)

## Scope

- Swept collision for projectiles: segment-vs-sphere/segment-vs-box intersection between consecutive tick positions
- Head and body hitbox collision differentiation for projectiles
- `hit_location` field on `DamageEvent` (`Head` | `Body`)
- Railgun headshot = instant death regardless of health (via hitscan in WEAPON-001, updated for hitboxes)
- Nailgun headshot = 30 HP damage, body hit = 5 HP damage
- Projectile spawn/impact network events for client rendering
- Sleeping players have no active hitboxes (cannot be hit by projectiles)
- Wall occlusion with swept collision (projectile stopped by walls)

## Non-goals

- Client-side projectile prediction
- Projectile bouncing or ricochet
- Multiple projectile types beyond nailgun
- Projectile gravity/drop

## Owner

Server agent (Rust simulation + networking protocol)

## Base commit

`main` commit `4e6a098`

## Worktree / branch

`/home/aiagent/slugger-projectile` / `work/server-002-projectile`

## Dependencies

- `main` at `4e6a098` (COMBAT-001, WEAPON-001, WEAPON-002, NETWORK-002, CLIENT-002 all merged)
- CHARACTER-001 (provides head/body hitbox definitions — both tasks can proceed in parallel; PROJECTILE-001 defines the hit_location interface that CHARACTER-001's hitboxes feed into)
- NETWORK-002 (combat message routing infrastructure exists)

## Owned files

Server:
- `server/src/sim/projectile.rs` (swept collision, hit_location on ProjectileHit)
- `server/src/sim/nailgun.rs` (headshot vs body damage differentiation if applicable)
- `server/src/sim/constants.rs` (hitbox dimension constants, shared with CHARACTER-001)
- `server/src/sim/mod.rs` (integrate swept collision, hit_location into damage events)
- `server/src/game_contract.rs` (add `hit_location` field to DamageEvent; add `ProjectileSpawnEvent`/`ProjectileImpactEvent` if needed)
- `server/src/protocol.rs` (projectile network message serialization)
- `server/tests/projectile_swept_collision.rs` (new tests for swept collision)
- `server/tests/projectile_headshot.rs` (new tests for head/body damage)

Do not edit:
- `client/src/network/` (networking owned by NETWORK-002)
- `server/src/voice_chat.rs` (voice chat, separate concern)

## Interfaces and assumptions

- Projectile positions advance per fixed 120 Hz tick
- Swept collision checks the segment from previous position to current position against hitboxes
- Head hitbox is smaller and positioned above body hitbox (from CHARACTER-001)
- `DamageEvent.hit_location` distinguishes Head vs Body hits
- Railgun headshot = instant kill (100 damage, regardless of current health)
- Nailgun headshot = 30 HP, body hit = 5 HP
- Sleeping players cannot be hit
- First valid intersection wins along the swept segment
- Server is authoritative; client renders projectiles from snapshots but never decides hits

## Acceptance criteria

- [ ] Swept collision: segment-vs-hitbox intersection between tick positions
- [ ] No projectile tunneling through thin hitboxes at 30 m/s speed
- [ ] Head hitbox collision produces `hit_location: Head` on DamageEvent
- [ ] Body hitbox collision produces `hit_location: Body` on DamageEvent
- [ ] Railgun headshot = instant death regardless of current health
- [ ] Nailgun headshot = 30 HP damage; body hit = 5 HP damage
- [ ] Sleeping players cannot be hit by projectiles
- [ ] Wall occlusion stops projectiles (swept collision vs arena walls)
- [ ] Projectile spawn/impact events serializable over network protocol
- [ ] Projectile system integrates into Simulation.step() damage event emission
- [ ] Chromium verification performed

## Testing requirements (mandatory)

**Functionality to test:** swept collision, head/body hitbox differentiation, hit_location on DamageEvent, railgun headshot instant kill, nailgun 5/30 damage, sleeping player exclusion, wall occlusion

**Test levels:**
- Unit tests: swept collision math (ray-segment vs sphere/box), hitbox intersection, hit_location assignment
- Integration tests: projectile + simulation integration, damage event emission with hit_location
- Browser tests: Chromium - projectile rendering from snapshots, hit effects

**Edge cases and failure conditions:**
- Fast projectile tunneling through thin hitbox between ticks
- Headshot vs body shot produces different damage amounts
- Railgun headshot kills player at 100 HP (instant kill)
- Sleeping player cannot be hit
- Wall stops projectile before it reaches player behind wall
- Multiple projectiles, multiple players

**Exact commands to execute:**
- `cargo test --manifest-path server/Cargo.toml` (server tests)
- `cargo clippy --manifest-path server/Cargo.toml --all-targets -D warnings`
- `cargo fmt --manifest-path server/Cargo.toml --check`
- `cargo build --release --manifest-path server/Cargo.toml`
- `./scripts/check.sh` (full validation)

**Required regression tests:**
- All existing projectile tests continue to pass
- All existing nailgun cadence tests continue to pass
- All COMBAT-001 health/damage tests continue to pass
- All WEAPON-001 railgun tests continue to pass

## Documentation requirements (mandatory)

**Testing documentation:** No new `docs/TESTING.md` commands required

**Other documentation:** `docs/ARCHITECTURE.md` (projectile swept collision subsystem), `docs/GAME_RULES.md` (headshot/body damage rules), `docs/NETWORK_PROTOCOL.md` (DamageEvent hit_location, projectile events)

**New fixtures/scripts/CI checks:** No new CI checks required

## Expected completion report

Use the format in `docs/AGENT_WORKFLOW.md`. The report MUST include:
- Task ID and summary
- Files modified
- Branch, worktree, base commit, final commit
- Tests added/changed
- Exact commands executed and actual results
- Untested behavior and why it remains untested
- Documentation updated
- Known limitations and remaining blockers
- Clear status: implemented/compiled/unit-tested/integration-tested/browser-verified/performance-tested/production-verified as applicable