# ADR-0006: Fixed 120 Hz Server Simulation Tick Rate

- Status: Accepted (baseline)
- Date: 2026-12-26
- Related: ADR-0002 (server authority), ADR-0005 (railgun lag compensation / history)

## Context

SLUGGER is a server-authoritative multiplayer arena shooter with fast, momentum-preserving bouncing movement. The simulation must be deterministic enough for testing, fair under network latency, and stable for collision/weapon resolution. The team needs a single timing baseline before Phase 1 (renderer, simulation, networking) so agents do not encode conflicting tick assumptions.

## Decision

Adopt a **fixed 120 Hz authoritative server simulation tick rate** as the initial baseline.

- Server simulation tick rate: **120 Hz** (baseline, agreed).
- Fixed physics/simulation timestep: **1/120 s = 8.333... ms**.
- Simulation uses the fixed timestep only. Variable frame time is never used as the physics timestep.
- Simulation is independent of client rendering and network send/receive frequency.
- Server simulation ticks are monotonic (`tick + 1` per fixed step) and are the authoritative time base for gameplay state.

Initial networking/presentation targets (configurable, subject to measurement):

| Parameter | Initial value | Notes |
| --- | ---: | --- |
| Server simulation | 120 Hz | Agreed baseline; configurable constant, not scattered literals |
| Physics timestep | 8.333 ms | Derived from simulation rate (`1/120 s`) |
| Network snapshots | 30 Hz | Independent of simulation; configurable |
| Client input transmission | 60 Hz | Independent of simulation/render; configurable |
| Client rendering | Independent, ideally 60+ FPS | Browser frame rate; never drives physics |
| Interpolation buffer | 100 ms initial target | Configurable; tuned for jitter/latency |
| Maximum catch-up steps | 8 | Bounded; overruns must be detected/reported |

## Why 120 Hz

- 8.333 ms steps give finer collision resolution than 60 Hz for fast bouncing spheres and near-miss railgun-relevant motion, reducing tunneling/ordering artifacts in a simple arena.
- 120 Hz is a common gameplay baseline that balances responsiveness and CPU cost better than unconstrained per-frame simulation.
- It provides a stable basis for lag-compensated hit tests (ADR-0005) and snapshot interpolation.
- 128 Hz was considered as a nearby alternative; 120 Hz is selected as the baseline because it maps cleanly to common timing intervals (8.333 ms) and is easy to compare against 60/128 in benchmarks. The rate remains configurable.

## Why simulation and snapshot rates are independent

- Simulation needs a stable fixed step for physics correctness and determinism.
- Snapshot rate is a bandwidth/latency tradeoff; sending every 120 Hz tick to every client is usually unnecessary.
- Clients render at display/browser cadence (often 60/120/144+ FPS) and should interpolate authoritative snapshots.
- Decoupling allows tuning snapshot/input rates without changing physics behavior.

## Required implementation rules

- Accumulator/fixed-step loop: advance simulation in `dt = 1/120 s` quanta; never pass variable render/network delta directly into physics.
- Bound catch-up to `max_catch_up_steps` (initial 8). If the accumulator exceeds the bound, process at most the bound and record/report an overrun; do not silently spiral.
- Do not silently skip simulation time and do not advance physics with a large variable timestep.
- Detect and report tick overruns (metric/log counter; visible in diagnostics/tests).
- Every snapshot carries/relates to authoritative server simulation tick(s). Snapshot scheduling runs on its own timer/ cadence.
- Client interpolation buffer uses snapshot tick/timestamp information from the 120 Hz simulation timeline; rendering FPS does not affect simulation.

## Performance and scalability considerations

- 120 Hz doubles simulation work versus 60 Hz; per-tick cost must stay bounded and measurable.
- Catch-up bounds protect worst-case spirals but can cause visible slowdown under sustained overload; overruns must be observable.
- Snapshot rate, input rate, and interest management can scale independently of simulation rate.
- Benchmark during Phase 1 integration at 60/120/128 Hz comparing server CPU, avg/worst tick execution time, tick overruns, collision consistency, and player-count scaling.

## Fixed vs tunable

Fixed/agreed by this decision:
- Server simulation is fixed-timestep and authoritative.
- Baseline simulation rate is 120 Hz.
- Variable frame time is never the physics timestep.
- Simulation/rendering/networking frequencies are decoupled.

Tunable initial defaults (configurable, measured):
- Snapshot rate (30 Hz initial).
- Client input send rate (60 Hz initial).
- Interpolation buffer (100 ms initial).
- Max catch-up steps (8 initial).
- Benchmark candidates for future rate changes (60/120/128 measured).

## Consequences

- SIMULATION-001, NETWORK-001, and RENDERER-001 must encode these assumptions.
- Tests must cover fixed timestep, tick progression, deterministic same-input runs, catch-up bound, overrun reporting, render-frequency independence, and snapshot-to-tick association/scheduling independence.
- Changing the baseline rate requires benchmark evidence and an ADR update/superseding decision.
