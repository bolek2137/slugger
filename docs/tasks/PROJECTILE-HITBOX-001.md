# PROJECTILE-HITBOX-001 — Correct Projectile Collision, Hitboxes and Edge Cases

## Goal

Audit and fix the server-authoritative projectile and hitbox systems to ensure
coherent, tested collision: continuous swept projectile-vs-hitbox collision,
head/body hitbox differentiation, wall occlusion, earliest-collision-wins
determinism, edge-case coverage, client hitbox visualization, performance
measurement, and documentation.

## Context

Binding contracts: `server/src/game_contract.rs` (HitboxConfig, HitLocation,
DamageEvent.hit_location, PlayerState), `server/src/sim/hitbox.rs`,
`server/src/sim/projectile.rs`, `server/src/sim/hitscan.rs`,
`server/src/sim/railgun.rs`, `server/src/sim/mod.rs`,
`server/src/sim/collision.rs`, `server/src/sim/motion.rs`,
`server/src/sim/constants.rs`, `client/src/renderer/humanoid.ts`,
`client/src/renderer/gameRenderer.ts`, `client/src/game/contract.ts`,
`docs/GAME_RULES.md`, `docs/ARCHITECTURE.md`, `docs/NETWORK_PROTOCOL.md`,
ADR-0002 (server-authoritative), ADR-0006 (fixed 120 Hz tick).

CHARACTER-001 and PROJECTILE-001 are integrated into `main` and provide:
- Head/body spherical hitboxes computed from authoritative player position
- Swept segment-vs-hitbox projectile collision
- Ray-vs-head/body hitscan with wall occlusion
- `hit_location` on DamageEvent (`Head` | `Body`)
- Nailgun headshot = 30 HP, body = 5 HP; railgun = 100 HP instant kill

Gaps to fill per PROJECTILE-HITBOX-001:

1. **Swept wall collision for projectiles**: Currently just bounds culling.
   Need swept segment-vs-arena-wall collision, earliest wall/player collision
   wins, projectile position set to impact point.
2. **Edge case tests**: tangent, zero velocity, wall corner, wall+player same
   step, lifetime/range clipping during a step, NaN/inf input, etc.
3. **Client hitbox visualization**: Development-only toggle showing head/body
   hitboxes using server dimensions/transforms.
4. **Performance benchmarking**: Measure tick time with multiple players +
   projectiles at 120 Hz.
5. **Documentation**: Update collision/hitbox docs, TESTING.md, PROJECT_STATUS.md.

## Scope

- Swept projectile-vs-arena-wall collision (4 vertical walls + floor + ceiling)
- Projectile position set to actual impact point
- Earliest collision wins between wall and player, deterministic tie-breaking
- Head/body overlap produces exactly one damage event
- Comprehensive edge case unit + integration tests
- Client dev-only hitbox visualization toggle
- Performance benchmark harness and results
- Documentation updates

## Non-goals

- Client-authoritative collision or hit registration
- Lag compensation / victim arbitration
- New game engine or physics library
- Changing weapon damage values, cadence, or charge time
- Changing movement physics

## Owner

Rust server agent + TypeScript client agent (Lead)

## Base commit

`main` commit `cdfbea7` (CHARACTER-001 + PROJECTILE-001 integrated, pushed)

## Worktree / branch

`/home/aiagent/slugger-projectile-hitbox` / `work/server-005-projectile-hitbox`

## Dependencies

- `main` at `cdfbea7` (CHARACTER-001 + PROJECTILE-001 integrated)
- No dependency on AUDIO-001

## Owned files

Server:
- `server/src/sim/projectile.rs` (swept wall collision, impact position)
- `server/src/sim/hitscan.rs` (review ray-vs-hitbox consistency)
- `server/src/sim/railgun.rs` (review consistency)
- `server/src/sim/hitbox.rs` (review consistency)
- `server/src/sim/mod.rs` (integration)
- `server/src/sim/constants.rs` (review constants)
- `server/src/game_contract.rs` (review DamageEvent.hit_location)
- `server/tests/projectile_swept_collision.rs` (extend with edge cases)
- `server/tests/projectile_headshot.rs` (extend with edge cases)
- `server/tests/projectile_wall_collision.rs` (new)
- `server/tests/projectile_edge_cases.rs` (new)
- `server/tests/perf_collision.rs` (new performance benchmark)

Client:
- `client/src/renderer/humanoid.ts` (add dev-only hitbox visualization)
- `client/src/renderer/gameRenderer.ts` (wire visualization toggle)
- `client/src/game/contract.ts` (if needed for viz toggle)

Do not edit:
- `server/src/voice_chat.rs` (voice chat, separate concern)
- `client/src/combat/` (combat UI/audio owned by CLIENT-002/AUDIO-001)
- `client/src/network/` (networking owned by NETWORK-002/003)

## Interfaces and assumptions

- Projectile radius added to hitbox radius (Minkowski sum) for swept tests
- Wall collision uses the same swept segment primitive as hitbox collision
- Earliest intersection (wall or player) wins; one impact per projectile
- Projectile position set to impact point, not end of segment
- Lifetime/range clipping: only test collisions within the valid traveled
  segment of this tick
- NaN/inf input rejected safely
- Client hitbox visualization uses same dimensions/transforms as server
- Visualization toggleable via dev flag, no gameplay impact

## Acceptance criteria

- [ ] Nailgun collision uses continuous swept collision (segment-vs-hitbox)
- [ ] Nailgun correctly distinguishes head and body hits
- [ ] Railgun correctly distinguishes head and body hits
- [ ] Wall occlusion works for both weapons (wall blocks player behind it)
- [ ] Earliest collision wins deterministically (wall or player)
- [ ] Edge, corner, tangency, boundary cases covered by tests
- [ ] Projectile range and lifetime respected when boundaries crossed mid-step
- [ ] Dead/sleeping players and projectile owners excluded
- [ ] Damage, scoring, lifecycle events occur exactly once
- [ ] Visible character proportions and authoritative hitboxes verified aligned
- [ ] Development hitbox visualization available (toggleable)
- [ ] Existing gameplay rules and 120 Hz simulation intact
- [ ] All relevant tests and builds pass
- [ ] Browser verification completed (Chromium)
- [ ] Performance results reported
- [ ] Documentation updated

## Testing requirements (mandatory)

**Functionality to test:** swept projectile collision, head/body differentiation,
wall occlusion, edge cases, lifetime/range clipping, damage/event consistency

**Test levels:**
- Unit tests: segment-vs-sphere, ray-vs-sphere, ray-vs-box, earliest collision,
  tangency, zero-length segment, NaN handling
- Integration tests: nailgun head/body, railgun head/body, wall blocking,
  corner collision, multiple targets, lethal damage + score, sleeping exclusion
- Browser tests: Chromium - hitbox visualization toggle
- Performance tests: tick time with multiple players + projectiles

**Edge cases and failure conditions:**
- Projectile starts inside/on hitbox boundary
- Projectile tangent to hitbox
- Projectile zero/small/large velocity
- Projectile parallel/directly into wall
- Projectile at wall edge/corner
- Projectile crosses target and wall same step
- Two targets overlap along path
- Head/body hitboxes overlap/touch
- Two collision candidates with identical distance
- Projectile expires/reaches max range mid-step
- Duplicate/duplicate impact events

**Exact commands to execute:**
- `cargo test --manifest-path server/Cargo.toml`
- `cargo clippy --manifest-path server/Cargo.toml --all-targets -D warnings`
- `cargo fmt --manifest-path server/Cargo.toml --check`
- `cargo build --release --manifest-path server/Cargo.toml`
- `npm --prefix client run test`
- `npm --prefix client run typecheck`
- `npm --prefix client run format:check`
- `npm --prefix client run lint`
- `npm --prefix client run build`
- `./scripts/check.sh`

**Required regression tests:**
- All existing projectile, nailgun, railgun, hitscan tests continue to pass
- All movement, combat, health tests continue to pass

**Manual verification:** Two real browser clients - hitbox visualization toggle,
projectile wall blocking, head/body hit registration

## Documentation requirements (mandatory)

**Testing documentation:** No new `docs/TESTING.md` commands required (uses
existing `cargo test`, `npm test`, `./scripts/check.sh`)

**Other documentation:**
- `docs/ARCHITECTURE.md` (collision/hitbox subsystem)
- `docs/GAME_RULES.md` (hitbox dimensions, head/body damage rules)
- `docs/NETWORK_PROTOCOL.md` (DamageEvent hit_location)
- `docs/PROJECT_STATUS.md` (task status, results)
- `docs/decisions/` (ADR if architecture changes)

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
