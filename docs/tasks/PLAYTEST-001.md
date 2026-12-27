# PLAYTEST-001 — Playtest Scenarios and Measurement for Phase 3

## Goal

Create repeatable playtest scenarios and collect measurements to validate the Phase 3 movement redesign. Determine whether movement is enjoyable, responsive, and balanced through actual testing, not code review alone. Use at least two real browser clients for combat and movement tests.

## Context

Binding contracts: `docs/GAME_RULES.md`, `docs/TESTING.md`, `docs/ARCHITECTURE.md`, all Phase 3 task specs.

Metrics to measure (from directive):

| Metric | Purpose |
|--------|---------|
| Average walking speed | Movement responsiveness |
| Acceleration and stopping time | Control quality |
| Actual jump apex | Verify 20× height |
| Jump duration | Understand vertical mobility |
| Grounded/airborne time | Understand arena dynamics |
| Railgun hit rate | Weapon balance |
| Railgun headshot percentage | Aiming difficulty |
| Nailgun hit rate | Projectile usefulness |
| Average player lifespan | Combat lethality |
| Average sleeping duration | Tactical respawn use |
| Health pickups per player | Pickup balance |
| Tick overruns | Server performance |

## Scope

- Playtest harness: automated measurement of movement and combat metrics
- Test scenarios: walking course, jump height verification, combat encounter, sleeping respawn
- Data collection: tick overruns, player positions, hit events, damage events
- Human playtest observations (qualitative)
- Repeatable test procedure documented
- At least two real browser clients
- Results recorded in Phase 3 completion report

## Non-goals

- Determining "fun" solely from automated metrics
- Permanent telemetry in production build
- Matchmaking or ranking systems

## Owner

QA/playtest agent

## Base commit

`main` commit `4e6a098`

## Worktree / branch

`/home/aiagent/slugger-playtest` / `work/test-003-playtest`

## Dependencies

- `main` at `4e6a098`
- MOVEMENT-001, CAMERA-001, NETWORK-003, BALANCE-001, VISUAL-001 (all must complete for meaningful playtests)
- No dependency on CHARACTER-001 (playtests work with spheres if humanoid not done)

## Owned files

- `scripts/playtest.py` (new — playtest harness and measurement)
- `docs/TESTING.md` (playtest procedures added)
- Test scenario definitions and result templates

Do not edit:
- `server/` source (read-only for measurement)
- `client/` source (read-only for measurement)

## Interfaces and assumptions

- Playtest harness connects two browser clients to local server
- Server exposes diagnostics (tick overruns, player states)
- Client exposes render diagnostics (frame time, draw calls)
- Measurements collected via browser console/logs or server diagnostics
- Test scenarios are deterministic given same inputs

## Acceptance criteria

- [ ] Playtest harness can connect two browser clients to local server
- [ ] Walking speed measured and documented
- [ ] Jump apex measured and verified at 20× character height (± documented tolerance)
- [ ] Railgun hit rate measured
- [ ] Railgun headshot percentage measured
- [ ] Nailgun hit rate measured
- [ ] Average player lifespan measured
- [ ] Tick overruns measured (should be 0 under normal load)
- [ ] Human playtest observations recorded
- [ ] Repeatable test procedure documented
- [ ] Results recorded in Phase 3 completion report

## Testing requirements (mandatory)

**Test levels:**
- Automated playtest: two-client movement and combat test
- Manual playtest: human observation of movement feel

**Edge cases and failure conditions:**
- High jump at arena edge
- Multiple simultaneous jumps
- Rapid fire during jump
- Server under load (tick overruns)

**Exact commands to execute:**
- `python3 scripts/playtest.py --scenario movement --duration 60`
- `python3 scripts/playtest.py --scenario combat --duration 120`
- `./scripts/check.sh` (full validation)

**Required regression tests:** None (playtest is new functionality)

**Manual verification:** Two human players walking, jumping, shooting in two browsers

## Documentation requirements (mandatory)

**Testing documentation:**
- `docs/TESTING.md` — add playtest procedures and metrics

**Other documentation:**
- Playtest results documented in Phase 3 completion report

**New fixtures/scripts/CI checks:**
- `scripts/playtest.py` (new — not a CI gate, local manual use)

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