# PERF-001 — Performance Profiling for 120 Hz Simulation with Walking/Jumping

## Goal

Profile the 120 Hz server simulation with the new walking/jumping movement system. Verify that tick execution time remains bounded, no per-tick allocations, collision checks are efficient, and the simulation stays stable with multiple players jumping simultaneously. Document performance measurements.

## Context

Binding contracts: `docs/ARCHITECTURE.md`, `docs/SIMULATION.md`, `docs/TESTING.md`, ADR-0006 (120 Hz fixed tick), MOVEMENT-001 (movement parameters).

Current state (from code inspection):
- Simulation uses BTreeMap for deterministic player ordering
- Collision is O(players) per tick (checks all walls/floor/ceiling per player)
- Projectile simulation is O(projectiles × players) per tick
- FixedStepAccumulator bounds catch-up to 8 steps
- No existing performance benchmarks

Phase 3 requirements:
- Average tick execution time measured
- Worst tick execution time measured
- Tick overruns measured (should be 0 under normal load)
- Multiple-player movement performance
- Multiple simultaneous jumps performance
- Projectile simulation performance
- Head/body hitbox collision checks performance
- CPU consumption measured
- Network traffic measured
- No per-tick allocations
- Test at intended maximum player count

## Scope

- Performance benchmark harness for server simulation
- Tick execution time instrumentation (avg, worst, overruns)
- Player count scaling test (2, 4, 8, 16 players)
- Simultaneous jump test (all players jump at once)
- Movement + projectile combined load test
- CPU and network traffic measurement
- Allocation profiling (verify no per-tick allocations)
- Results documented in Phase 3 completion report

## Non-goals

- Production profiling in deployed build
- Client-side rendering performance (VISUAL-001 covers renderer perf)
- Network optimization beyond measurement

## Owner

QA/performance agent

## Base commit

`main` commit `4e6a098`

## Worktree / branch

`/home/aiagent/slugger-perf` / `work/test-004-perf`

## Dependencies

- `main` at `4e6a098`
- MOVEMENT-001 (movement system to profile)
- No dependency on CHARACTER-001/PROJECTILE-001/AUDIO-001

## Owned files

- `scripts/perf_benchmark.py` (new — performance benchmark harness)
- `server/tests/perf_tick.rs` (new — tick timing tests, if applicable)
- Performance results documentation

Do not edit:
- `server/` source (read-only for measurement, unless optimization needed)
- `client/` source (read-only for measurement)

## Interfaces and assumptions

- Server simulation tick timing accessible via diagnostics
- Benchmark runs simulation headless (no rendering, no network)
- Synthetic input generation for movement and jump commands
- Player count scaling tested

## Acceptance criteria

- [ ] Average tick execution time measured and documented
- [ ] Worst tick execution time measured and documented
- [ ] Tick overruns = 0 under normal load (≤8 players, normal movement)
- [ ] Multiple players (8+) moving and jumping simultaneously without overruns
- [ ] All players jumping simultaneously without overruns
- [ ] No per-tick allocations (verified via profiling or code review)
- [ ] Collision checks efficient (O(players) per tick)
- [ ] CPU consumption documented
- [ ] Network traffic documented (snapshot size at 30 Hz)
- [ ] 120 Hz simulation stable under load
- [ ] Performance results documented in Phase 3 completion report

## Testing requirements (mandatory)

**Test levels:**
- Performance benchmarks: tick timing, player scaling, simultaneous jumps
- Allocation verification: code review + profiling if available

**Edge cases and failure conditions:**
- 16 players all jumping at once
- Maximum projectile count (all players firing nailgun)
- Sustained load over 60 seconds
- Server under CPU stress

**Exact commands to execute:**
- `python3 scripts/perf_benchmark.py --players 8 --duration 60`
- `python3 scripts/perf_benchmark.py --players 16 --duration 60`
- `cargo test --manifest-path server/Cargo.toml` (ensure no regressions)
- `./scripts/check.sh` (full validation)

**Required regression tests:** None (performance is new functionality)

**Manual verification:** Run benchmarks, record results

## Documentation requirements (mandatory)

**Testing documentation:**
- `docs/TESTING.md` — add performance benchmark procedures

**Other documentation:**
- Performance results documented in Phase 3 completion report

**New fixtures/scripts/CI checks:**
- `scripts/perf_benchmark.py` (new — not a CI gate, local manual use)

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