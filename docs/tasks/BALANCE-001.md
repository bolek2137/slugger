# BALANCE-001 — Gameplay Configuration and Combat Balancing for Walking/Jumping

## Goal

Centralize all movement and combat tuning values in a single location, rebalance combat around the new walking/jumping movement model, and ensure existing damage values (railgun 100/headshot instant kill, nailgun 5/30 headshot) remain unchanged. Document all gameplay parameter decisions with rationale.

## Context

Binding contracts: `server/src/sim/constants.rs`, `server/src/game_contract.rs` (MovementConfig), `docs/GAME_RULES.md`, `docs/ARCHITECTURE.md`, ADR-0009 (nailgun 5 dmg), Phase 2 damage values are definitive and must not change.

Definitive values (must NOT change):
- Normal spawn health: exactly 100 HP
- Health pickup: exactly +1 HP, no cap, accumulates
- Respawn health: exactly 100 HP
- Railgun: 2-second charge, 100 damage body, instant death on headshot, hitscan, walls block
- Nailgun: 4 shots/second, 5 damage body, 30 damage headshot, server projectiles
- Headshot: separate head/body hitboxes, bone-crunch sound on confirmed headshot

Balancing parameters (may change with documented proposal):
- Walking speed, acceleration, friction
- Gravity, jump timing
- Knockback strength
- Nailgun projectile velocity, lifetime, range
- Hitbox dimensions and placement
- Health pickup rarity and distribution
- Weapon sound volume and feedback

## Scope

- Centralize all movement tuning values in `server/src/sim/constants.rs` (or a new gameplay constants module)
- Document each value with gameplay rationale
- Rebalance knockback for walking/jumping movement (not bouncing)
- Adjust nailgun projectile parameters for 3D combat (players jump high)
- Review health pickup distribution for taller arena
- Ensure all Phase 2 damage values remain unchanged
- Create `docs/GAME_RULES.md` updates for new movement model
- Unit tests for constants validity
- Integration tests verifying damage values unchanged

## Non-goals

- Changing definitive damage values (railgun 100, nailgun 5/30, health 100/+1)
- Changing jump height requirement (20× character height)
- Changing spawn health (100 HP)
- New weapons or weapon types

## Owner

Rust gameplay agent (server configuration and balancing)

## Base commit

`main` commit `4e6a098`

## Worktree / branch

`/home/aiagent/slugger-balance` / `work/server-004-balance`

## Dependencies

- `main` at `4e6a098`
- MOVEMENT-001 (defines movement parameters that need tuning values)
- NETWORK-003 (if network config values needed)

## Owned files

Server:
- `server/src/sim/constants.rs` (centralize all tuning values)
- `server/src/game_contract.rs` (MovementConfig defaults)
- `server/src/sim/mod.rs` (if integration points need config)
- `server/tests/balance_constants.rs` (new)
- `docs/GAME_RULES.md` (tuning values documentation)

Do not edit:
- `client/` (client values owned by CAMERA-001, VISUAL-001)
- `server/src/voice_chat.rs` (voice chat, separate concern)

## Interfaces and assumptions

- All gameplay constants in one file (`server/src/sim/constants.rs`)
- MovementConfig defaults reference constants
- Damage values hardcoded in game_contract.rs (RAILGUN_DAMAGE=100, NAILGUN_DAMAGE=5) remain unchanged
- Jump velocity derived from formula: v0 = sqrt(2 × g × H_jump), not hardcoded independently
- Arena dimensions centralized and referenced by both server and client contract

## Acceptance criteria

- [ ] All movement/combat tuning values centralized in `server/src/sim/constants.rs`
- [ ] Each value has documented gameplay rationale
- [ ] Railgun damage remains 100 HP (body) and instant kill (headshot)
- [ ] Nailgun damage remains 5 HP (body) and 30 HP (headshot)
- [ ] Spawn health remains 100 HP
- [ ] Health pickup remains +1 HP, no cap
- [ ] Respawn health remains 100 HP
- [ ] Jump velocity derived from 20× height formula, not independently hardcoded
- [ ] Knockback parameters configurable and compatible with walking/jumping
- [ ] Nailgun projectile parameters suitable for 3D combat
- [ ] Unit tests verify constants are finite and positive
- [ ] Integration tests verify damage values unchanged
- [ ] Chromium verification performed

## Testing requirements (mandatory)

**Functionality to test:** constant validity, damage value preservation, jump velocity formula, knockback configuration

**Test levels:**
- Unit tests: constants finite/positive, jump velocity formula, MovementConfig defaults
- Integration tests: railgun/nailgun damage values unchanged through combat flow

**Edge cases and failure conditions:**
- Zero or negative gravity (rejected)
- Jump velocity that doesn't match 20× height formula
- Damage value accidentally changed in combat flow

**Exact commands to execute:**
- `cargo test --manifest-path server/Cargo.toml` (server tests)
- `cargo clippy --manifest-path server/Cargo.toml --all-targets -D warnings`
- `cargo fmt --manifest-path server/Cargo.toml --check`
- `cargo build --release --manifest-path server/Cargo.toml`
- `./scripts/check.sh` (full validation)

**Required regression tests:**
- All existing COMBAT-001 health/damage tests continue to pass
- All existing WEAPON-001 railgun tests continue to pass
- All existing WEAPON-002 nailgun tests continue to pass

**Manual verification:** Two real browser clients - combat balance with walking/jumping

## Documentation requirements (mandatory)

**Testing documentation:** No new `docs/TESTING.md` commands required

**Other documentation:**
- `docs/GAME_RULES.md` — all tuning values documented
- `docs/ARCHITECTURE.md` — constants centralization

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