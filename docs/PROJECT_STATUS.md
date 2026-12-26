# Project Status (Execution Ledger)

This is the authoritative execution ledger for SLUGGER. The Lead maintains it. Update it whenever a task starts, a subagent is assigned or completes, a branch is integrated, acceptance criteria are verified, a blocker appears or is resolved, a milestone changes status, or a task is completed/deferred. Do not silently drop unfinished tasks.

**Last verified:** 2026-12-26 (Lead, from actual Git/files/command results in this workspace)

## Current phase / milestone

- **Phase:** Bootstrap (development environment + testing/validation framework).
- **Milestone target (next):** Milestone 001 — two bouncing players in one shared arena (Phase 1: RENDERER-001 + SIMULATION-001 + NETWORK-001 integrated). Not started.
- **Current focus:** Bootstrap stabilization + architecture timing decision (ARCH-001). Phase 1 implementation must not start until bootstrap acceptance is confirmed and ARCH-001 timing baseline is recorded (done in docs; verify before launch).

## Repository / worktree state (verified)

| Path | Branch | HEAD | Status |
| --- | --- | --- | --- |
| `/home/aiagent/slugger` | `main` | `94fc6fc` Add landing page for blaze.pl/slugger | Clean, untouched during bootstrap task work |
| `/home/aiagent/slugger-bootstrap` | `work/bootstrap-001-environment` | `12a49d5` (+ this status-record commit) | Lead integration worktree |
| `/home/aiagent/slugger-client` | `work/client-001-bootstrap` | `4db311d` client: bootstrap Vite TypeScript WebGL2 regl scaffold | Client bootstrap committed; merged into lead |
| `/home/aiagent/slugger-server` | `work/server-001-bootstrap` | `b694b83` server: bootstrap Tokio server skeleton with root VERSION contract | Server bootstrap committed; merged into lead |

Notes:
- Root public landing page `index.html` is unchanged (same SHA-256 as `main`) and `https://blaze.pl/slugger` hosting integration is already deployed (preserve).
- No task commits were made directly to `main`.

## Task ledger

### BOOTSTRAP-001 — Development Environment
- **Owner:** Lead (Big Pickle) with client/server subagent delegation.
- **Status:** Implemented and locally verified on lead branch; pending final Lead acceptance record / merge decision to `main`.
- **Branches/worktrees:** `work/client-001-bootstrap` (`/home/aiagent/slugger-client`), `work/server-001-bootstrap` (`/home/aiagent/slugger-server`), integrated into `work/bootstrap-001-environment` (`/home/aiagent/slugger-bootstrap`).
- **Evidence (verified):**
  - Server bootstrap `b694b83` integrated (`b012299` merge). `cargo test --manifest-path server/Cargo.toml` PASS (5 unit + 1 integration + 0 doc-tests). `slugger-server --version` => `slugger-server 0.1.0`.
  - Client bootstrap `4db311d` integrated (`1d1e679` merge). Client checks PASS: typecheck, lint, format:check, vitest (4 files, 12 tests), build.
  - Unified `./scripts/check.sh` PASS on lead branch (includes VERSION validation, client checks/build, server fmt/clippy/tests/release build, version parity).
  - Version parity PASS: root `VERSION` `0.1.0`, client build contains `0.1.0`, server reports `slugger-server 0.1.0`.
- **Acceptance gaps / blockers:**
  - Chromium WebGL2/regl render: PASS (Playwright Chromium 159.0.8154.6, SwiftShader, canvas 31230 distinct colors).
  - Firefox positive WebGL2 render: NOT VERIFIED in this headless sandbox (Playwright Firefox 159.0, `canvas.getContext("webgl2")` returned null / `FEATURE_FAILURE_WEBGL_EXHAUSTED_DRIVERS`); graceful error UI path PASS. Needs real desktop Firefox confirmation.
  - Browser smoke test is local/manual (`scripts/verify_browser.py --report-only`), not a CI gate.
  - Changes are not merged to `main`.

### BOOTSTRAP-002 — Testing and Validation Framework
- **Owner:** Lead (Big Pickle).
- **Status:** Implemented on lead branch; locally verified.
- **Evidence (verified):** `8b962fc` added canonical `scripts/check.sh`, updated `scripts/check_version.py`, CI workflow uses `./scripts/check.sh`, `docs/TESTING.md` is canonical testing reference, `docs/tasks/TEMPLATE.md` and `docs/AGENT_WORKFLOW.md` include mandatory testing/documentation rules. `./scripts/check.sh` PASS. `python3 scripts/verify_browser.py --report-only` run (Chromium PASS, Firefox env-limited, error-ui PASS).
- **Gaps / blockers:** same Firefox/WebGL2 environment limitation; no CI GitHub Actions run recorded in this session (local equivalent passed).

### PROJECT-001 — Permanent Agent Operating Rules
- **Owner:** Lead (Big Pickle).
- **Status:** Complete on lead branch (docs-only). Not merged to `main`.
- **Branch/worktree:** `work/bootstrap-001-environment` / `/home/aiagent/slugger-bootstrap`.
- **Base commit:** `8b962fc`. **Final commits:** `8748b2c` (rules/ledger/template), follow-up status-record commit.
- **Evidence:** `AGENTS.md` rewritten as mandatory entry point (startup, context recovery, task lifecycle, autonomy/escalation, Git worktree discipline, mandatory testing, docs discipline, subagent coordination, milestones, completion/handover, instruction priority). `docs/PROJECT_STATUS.md` created with verified repo/worktree/task state. `docs/tasks/TEMPLATE.md` updated with mandatory testing + expected completion report requirements. Cross-references added (`docs/TESTING.md`, `docs/AGENT_WORKFLOW.md`). `./scripts/check.sh` PASS after changes.
- **Acceptance gaps:** none identified for this docs task; lead-branch merge to `main` still pending separately.

### ARCH-001 — Establish 120 Hz Server Simulation Tick Rate
- **Owner:** Lead (Big Pickle).
- **Status:** Complete on lead branch (docs/decision-only). Not merged to `main`.
- **Branch/worktree:** `work/bootstrap-001-environment` / `/home/aiagent/slugger-bootstrap`.
- **Base commit:** `05bcf0c`. **Final commit:** `12a49d5` (+ this status-record commit).
- **Evidence:** Added `docs/decisions/ADR-0006-fixed-simulation-tick-rate.md`; updated `docs/ARCHITECTURE.md`, `docs/NETWORK_PROTOCOL.md`, `docs/PROJECT.md`, `docs/RENDERER.md`, new `docs/SIMULATION.md`, `docs/TESTING.md`, and Phase 1 task specs (`docs/tasks/SIMULATION-001.md`, `docs/tasks/NETWORK-001.md`, `docs/tasks/RENDERER-001.md`) for 120 Hz fixed timestep baseline, decoupled 30 Hz snapshots / 60 Hz input / 100 ms interp buffer / 8 max catch-up, tick-overrun and timing test requirements. `./scripts/check.sh` PASS after changes.
- **Acceptance gaps:** no code implementation yet (docs-only decision); benchmark 60/120/128 Hz required during Phase 1 integration.

## Pending tasks (planned)

| Task | Objective | Dependencies | Status |
| --- | --- | --- | --- |
| RENDERER-001 | Renderer foundation / arena & ball visuals foundation per task spec | BOOTSTRAP-001 accepted baseline; ARCH-001 timing baseline | Pending (spec updated: `docs/tasks/RENDERER-001.md`) |
| SIMULATION-001 | Simulation foundation / fixed 120 Hz movement/bounce per task spec | BOOTSTRAP-001 accepted baseline; ARCH-001 timing baseline | Pending (spec updated: `docs/tasks/SIMULATION-001.md`) |
| NETWORK-001 | Networking foundation / authoritative session+snapshot loop per task spec | BOOTSTRAP-001 accepted baseline; SIMULATION-001 timing/contracts; ARCH-001 | Pending (spec updated: `docs/tasks/NETWORK-001.md`) |

Phase 2/3 (not started): railgun, nailgun, health, respawn, HUD, audio, playtesting, performance validation. Do not start before Phase 1 milestone acceptance.

## Active owners / integration status

- **Lead (Big Pickle):** owns integration, project continuity, this ledger. No active subagents at time of verification.
- **Integration:** server and client bootstrap branches merged into `work/bootstrap-001-environment`; lead branch not merged to `main`.

## Known blockers / risks

- Firefox positive WebGL2 rendering not verified in this headless sandbox (error path verified). Requires real desktop Firefox/manual confirmation.
- CI workflow not executed on GitHub Actions in this session (local canonical check passed).
- `main` does not yet contain bootstrap implementation commits (they are on `work/bootstrap-001-environment`).
- `scripts/check.sh` step 10 builds server in release mode (additional build time/cost) to satisfy production-build validation.

## Next actionable steps (verified priority)

1. Confirm bootstrap acceptance evidence (including Firefox manual/WebGL2-capable verification when available) and record outcome.
2. Merge `work/bootstrap-001-environment` to `main` only after review + `./scripts/check.sh` passes and acceptance is recorded.
3. Before launching Phase 1 agents, Lead verifies all three Phase 1 specs/contracts are consistent with ADR-0006 (120 Hz sim, 30 Hz snapshots, 60 Hz input, 100 ms interp buffer, 8 max catch-up steps) and that agents read updated docs.
4. Prepare Phase 1 task contracts/interfaces, then start RENDERER-001 / SIMULATION-001 / NETWORK-001 in isolated worktrees with explicit ownership.

## Architecture decisions (recent)

- **ARCH-001 / ADR-0006 (2026-12-26, Lead):** Fixed authoritative server simulation tick rate **120 Hz** (`dt=1/120s`), fixed-timestep only (never variable frame dt for physics). Snapshots 30 Hz / input 60 Hz / interpolation buffer 100 ms / max catch-up 8 are initial configurable targets. Snapshot scheduling independent of simulation; clients interpolate by simulation tick. Benchmark 60/120/128 Hz during Phase 1 integration; keep 120 Hz baseline unless measurements show material problem.
