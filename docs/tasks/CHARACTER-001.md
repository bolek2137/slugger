# CHARACTER-001 — Humanoid Character Model with Head/Body Hitboxes

## Goal

Replace the server-authoritative sphere player representation with a humanoid character model having separate head and body hitboxes. The client renders humanoid player models (head, torso, arms, legs — simple geometric blocks), but all hit detection remains server-authoritative using separate head and body hitboxes. Headshot vs body hit distinction enables railgun instant-kill headshots and nailgun 5/30 HP damage differentiation.

## Context

Binding contracts: `client/src/game/contract.ts` (PROTOCOL_VERSION=2), `server/src/game_contract.rs` (WeaponId, FireCommand, ShotResult, DamageEvent, PlayerState), `docs/GAME_RULES.md`, `docs/ARCHITECTURE.md`, ADR-0001 (renderer-regl), ADR-0002 (server-authoritative), ADR-0006 (fixed 120 Hz tick).

Phase 2 gameplay requirements:
- Head hitbox follows character's head position; body hitbox follows torso position
- Hitboxes separate from visible model geometry
- Hitbox dimensions configurable via simulation config
- Server-authoritative hit registration (client never decides headshot)
- Head and body intersections distinguishable (railgun headshot = instant death regardless of health; nailgun headshot = 30 HP, body hit = 5 HP)
- Sleeping players have no active hitboxes

## Scope

- Humanoid character model: head, torso, arms, legs — simple geometric blocky style rendered on client
- Configurable character dimensions (head radius, torso dimensions, arm/leg dimensions)
- Player model follows authoritative player position/velocity from server snapshots
- Separate head hitbox and body hitbox, both server-authoritative
- Hitboxes separate from visible model geometry
- Hitbox dimensions configurable via `server/src/sim/constants.rs` or new tuning section
- Hit registration remains server-authoritative; client never decides hits
- Head/body intersection distinguishable via hit_location on DamageEvent
- Sleeping players have no active hitboxes (no hitbox, not rendered)
- Wall occlusion and first valid intersection rules remain in effect

## Non-goals

- Client-side gameplay prediction (server remains authoritative)
- Full character animation system (idle, walk, run cycles)
- Ragdoll physics
- Arm and leg damage multipliers
- Multiple character models or customization
- Complex animations

## Owner

Renderer agent (client-side rendering) + Server agent (hitbox simulation, server-owned)

## Base commit

`main` commit `4e6a098`

## Worktree / branch

`/home/aiagent/slugger-character` / `work/renderer-002-character`

## Dependencies

- `main` at `4e6a098` (COMBAT-001, WEAPON-001, WEAPON-002, NETWORK-002, CLIENT-002 all merged)
- Phase 1 contracts (client/src/game/contract.ts, server/src/game_contract.rs)
- SIMULATION-001 (movement physics)
- RENDERER-001 (arena renderer)

## Owned files

Client:
- `client/src/renderer/` (humanoid rendering — head/torso/limb geometry)
- `client/src/game/contract.ts` (add hit_location to DamageEvent if needed)
- `client/src/main.ts` (integrate humanoid renderer)

Server:
- `server/src/sim/constants.rs` (hitbox dimension tuning constants)
- `server/src/sim/mod.rs` (integrate hitbox tracking into Simulation)
- `server/src/game_contract.rs` (add hit_location field to DamageEvent)

Do not edit:
- `client/src/network/` (networking owned by NETWORK-002)
- `server/src/voice_server/` (voice server, separate concern)
- `server/src/sim/voice_chat.rs` (voice chat, separate concern)

## Interfaces and assumptions

- Player positions and velocities remain server-authoritative from `Simulation`
- Head hitbox follows character head position (offset above torso); body hitbox follows torso position
- Both hitboxes are separate from visible model geometry
- Hitbox dimensions are configurable via simulation constants
- Server-authoritative hit registration: client never decides hits
- Head and body intersections distinguishable via `hit_location` on `DamageEvent` (`Head` | `Body`)
- Sleeping players have no active hitboxes
- Renderer renders humanoid model at server-authoritative positions from interpolated snapshots

## Acceptance criteria

- [ ] Humanoid player model renders (head, torso, arms, legs — simple geometric blocks)
- [ ] Player color stable per player ID (from `PLAYER_COLORS` in contract.ts)
- [ ] Head hitbox follows character head position
- [ ] Body hitbox follows torso position
- [ ] Hitboxes separate from visible model geometry
- [ ] Hitbox dimensions configurable via simulation config
- [ ] Hit registration server-authoritative (client never decides hits)
- [ ] Head and body intersections distinguishable (railgun headshot kills regardless of health; nailgun headshot = 30 HP, body = 5 HP)
- [ ] Sleeping players have no active hitboxes (no hitbox, no rendering)
- [ ] Wall occlusion works with hitboxes
- [ ] First valid intersection wins (head before body when overlapping)
- [ ] Multiple players render correctly
- [ ] Chromium and Firefox verification performed

## Testing requirements (mandatory)

**Functionality to test:** humanoid rendering, head/body hitboxes, hit registration, hitbox dimensions, sleeping player exclusion, hit_location on DamageEvent

**Test levels:**
- Unit tests: hitbox math, hitbox-player position tracking, hitbox-dimension configuration, sleep/wake state, hit_location serialization
- Integration tests: renderer + simulation integration, hitbox follows player movement
- Browser tests: Chromium and Firefox - humanoid rendering, hitbox visualization, sleeping player invisibility

**Edge cases and failure conditions:**
- Sleeping player has no hitbox (can't be hit)
- Head hitbox smaller than body hitbox
- Hitbox follows player movement (bouncing, steering)
- Multiple players with different hitbox positions
- Headshot vs body hit produces different DamageEvent.hit_location values

**Exact commands to execute:**
- `cargo test --manifest-path server/Cargo.toml` (server tests)
- `cargo clippy --manifest-path server/Cargo.toml --all-targets -D warnings`
- `cargo fmt --manifest-path server/Cargo.toml --check`
- `npm --prefix client run test` (client tests)
- `npm --prefix client run format:check`
- `npm --prefix client run lint`
- `./scripts/check.sh` (full validation)
- `python3 scripts/verify_multiplayer.py --duration 10` (two-client multiplayer verification)

**Required regression tests:**
- All Phase 1 simulation tests continue to pass
- All COMBAT-001 health/damage tests continue to pass
- All WEAPON-001 railgun tests continue to pass
- All WEAPON-002 nailgun tests continue to pass

**Manual verification:** Two real browser clients - humanoid characters visible, hit registration correct, sleeping players invisible

## Documentation requirements (mandatory)

**Testing documentation:** No new `docs/TESTING.md` commands required (uses existing `cargo test`, `npm test`, `verify_multiplayer.py`)

**Other documentation:** `docs/ARCHITECTURE.md` (humanoid rendering, hitbox subsystem), `docs/GAME_RULES.md` (hitbox dimensions, head/body rules), `docs/RENDERER.md` (humanoid rendering), `docs/NETWORK_PROTOCOL.md` (DamageEvent includes hit_location)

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