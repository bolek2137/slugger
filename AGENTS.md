# Agent Instructions — Mandatory Entry Point

This file is the mandatory entry point for every agent and automated contributor working on SLUGGER. Read it before doing any work.

## 1. Mandatory startup

Before acting:

1. Read `AGENTS.md` (this file).
2. Read `docs/PROJECT_STATUS.md` and treat it as the authoritative execution ledger.
3. Inspect actual Git state: `git status --short --branch`, `git worktree list`, `git branch -v`, recent commits.
4. Read the assigned task spec under `docs/tasks/` (use `docs/tasks/TEMPLATE.md` for new tasks).
5. Read the relevant project docs/ADRs for the subsystem you will touch.
6. Verify recorded progress against the actual repository state before continuing.

Required reading (always): `docs/PROJECT.md`, `docs/PROJECT_STATUS.md`, `docs/AGENT_WORKFLOW.md`, `docs/GIT_WORKFLOW.md`, `docs/DEVELOPMENT.md`, `docs/TESTING.md`.

Subsystem reading (as applicable): gameplay/simulation `docs/GAME_RULES.md` + `docs/ARCHITECTURE.md`; renderer `docs/RENDERER.md` + `docs/ARCHITECTURE.md`; networking `docs/NETWORK_PROTOCOL.md` + `docs/ARCHITECTURE.md`; deployment/release `docs/DEPLOYMENT.md` + `docs/RELEASE.md`; licensing/dependencies/assets `LICENSE.md`.

Repository documentation takes precedence over assumptions from previous conversations or agent memory. Never assume an implementation, merge, test, or milestone is complete solely because an earlier agent reported it; verify evidence in Git, files, and command results.

### Language and process ownership (mandatory)

- The only authoritative game server is the Rust/Tokio binary under `server/`. Simulation, physics, movement, collision, authoritative player/match state, sessions, input validation and snapshot generation are Rust responsibilities.
- Browser-only TypeScript under `client/` owns input collection, WebGL/regl rendering, browser WebSocket transport, interpolation and presentation. It must never run as a game server or decide authoritative outcomes.
- `client/**` must not import Node server modules (`node:http`, `node:net`, `node:dgram`, etc.) or contain an HTTP/WebSocket listener, authoritative simulation, server-side session store, or duplicated gameplay rules. Vite config/tests may use Node APIs for build tooling only.
- `shared/` contains protocol/schema/constants documentation, not a second gameplay implementation. No TypeScript authoritative simulation, Node.js game server, WASM simulation, or cross-language simulation dependency is permitted.
- TypeScript server-side-looking names are not evidence of ownership: a module is server-side only when it runs in the Rust `server/` process. Client networking remains browser code and communicates only through the versioned protocol.
- Any proposal to change this boundary is an architecture change requiring an ADR and project-owner review.

## 2. Session start / context recovery (Lead)

At the beginning of every new Lead session or after context loss:

1. Read this file and `docs/PROJECT_STATUS.md`.
2. Inspect actual Git branches/worktrees and relevant task specs.
3. Verify recorded progress against the actual repository state.
4. Identify the highest-priority outstanding work and blockers.
5. Continue from the verified state.

Update `docs/PROJECT_STATUS.md` whenever a task starts, a subagent is assigned or completes, a branch is integrated, acceptance criteria are verified, a blocker appears/resolves, a milestone changes, or a task is completed/deferred. Do not silently drop unfinished tasks.

## 3. Task lifecycle and ownership

- Every meaningful implementation task must have a spec under `docs/tasks/` using `docs/tasks/TEMPLATE.md`.
- Each task must define objective, scope/non-goals, owner, file/subsystem ownership, dependencies, shared interfaces, acceptance criteria, required tests, documentation requirements, and expected completion report.
- One task has one clearly accountable owner. The Lead owns assignment, dependencies, integration, and project continuity.
- Work only on assigned/owned files. Do not make overlapping changes to files owned by another active agent without coordination.
- Shared files (`VERSION`, root manifests, protocol schema, CI, release scripts, global config) require Lead/integrator coordination.
- Do not perform unrelated cleanup or broad formatting.

## 4. Autonomous operation and escalation

Agents work autonomously. Do not ask for routine approvals and do not create approval gates for ordinary technical decisions.

Agents may independently: implement assigned work; refactor within ownership boundaries; add justified dependencies after checking maintenance, license, browser support, and size; add/run tests; update docs; create isolated worktrees/branches; commit completed work; resolve ordinary merge conflicts; integrate when criteria/checks pass; fix CI; perform development/staging verification.

Use safe, reversible defaults and document material decisions.

Escalate to the user only when a decision materially affects: agreed architecture or gameplay scope; security, credentials, or sensitive information; licensing/legal obligations; destructive/irreversible operations; persistent user data or migrations; production deployment or public release; significant recurring costs; or an unresolved ambiguity that cannot be safely resolved within agreed requirements. Production deployment and public shipping require explicit project-owner authorization.

Avoid repetitive progress updates and coordination theatre. Communicate meaningful changes, blockers, and completed milestones.

## 5. Git and worktree discipline

Follow `docs/GIT_WORKFLOW.md` and ADR-0003.

- One task = one task branch = one isolated worktree. Never share a writable checkout.
- Task agents do not commit directly to `main`. Keep `main` buildable.
- Inspect `git status`, branch, and HEAD before work. Do not modify another agent's uncommitted work or another worktree/branch.
- The Lead coordinates integration; the Lead may merge completed task branches autonomously after review and required checks pass.
- Do not discard unmerged work. Never force-push, rewrite shared history, or run destructive Git commands without explicit authorization.
- Every completion report must identify branch, worktree, base commit, and final commit.

## 6. Mandatory testing policy

Testing is part of implementation, not a separate cleanup phase. Every implementation task that introduces, modifies, or fixes functionality MUST include appropriate tests.

- Add appropriate unit tests; add integration tests where component interactions matter; add regression tests for fixed bugs.
- Cover relevant edge cases and failure conditions.
- Run targeted checks and the canonical `./scripts/check.sh` from the repository root (see `docs/TESTING.md`).
- Report actual results. Never claim a test passed unless it was actually executed.
- If automated testing is impractical, provide a repeatable manual verification procedure and document the limitation. Do not add meaningless tests for coverage metrics.

`docs/TESTING.md` is the canonical testing reference. Whenever a task introduces or changes a test command, testing framework, fixture convention, browser verification procedure, CI check, or testing workflow, update `docs/TESTING.md` in the same task (and update `docs/tasks/TEMPLATE.md` when testing requirements change permanently).

## 7. Documentation discipline

Documentation is part of implementation.

- Update docs when behavior or interfaces change. Keep commands/examples executable and verified.
- Update relevant architecture docs and record material architectural decisions in ADRs (`docs/decisions/`).
- Avoid duplicate or contradictory documentation; remove obsolete instructions when replacing procedures.
- Never document unverified behavior as implemented.

## 8. Subagent coordination

The Lead may delegate to subagents. Before delegation define: task scope, owner, isolated worktree/branch, file ownership, shared interfaces, acceptance criteria, and test expectations. Subagents work independently within boundaries. The Lead owns integration and verifies combined behavior. Do not make agents wait unnecessarily when they can work against documented interfaces/test fixtures.

## 9. Milestone-driven development

Every major phase must have an explicit runnable milestone. Progress through working integrated results, not isolated modules.

Current direction: Bootstrap (dev environment + testing framework) → Phase 1 (renderer, simulation, networking) → Milestone 001 (two bouncing players in one shared arena) → Phase 2 (railgun, nailgun, health, respawn) → Phase 3 (HUD, audio, playtesting, performance). Do not start later phases before milestone acceptance criteria are verified.

## 10. Completion and handover

Before marking a task complete: verify acceptance criteria; review the full diff; run required validation; verify integration where applicable; update `docs/PROJECT_STATUS.md`; record the final commit.

Every completion report must include: task ID; summary; files modified; branch, worktree, base commit, final commit; tests added/changed; exact commands executed; actual results; documentation updated; known limitations; remaining blockers. Distinguish clearly between implemented, compiled, unit tested, integration tested, browser verified, performance tested, and production verified. A successful build does not prove runtime correctness.

Never silently convert unfinished work into completed work.

## 11. Integration — Lead coordination (efficient parallel integration)

The Lead integrates independently completed subagent work. Do not reimplement what a subagent has already built; review Git diffs and preserve valid work.

### 11.1 Establish integration status

For every completed subagent, record before integration:

- Task ID, branch, and worktree
- Base commit and final commit
- Files changed
- Tests executed and results
- Dependencies on other tasks
- Known interface or integration concerns

Use Git to inspect actual differences (`git log`, `git diff --stat`, `git show`). Do not reread the entire repository.

### 11.2 Review by diff

- Inspect commit history and changed-file lists.
- Review diffs relative to the common base (`git diff base..branch`).
- Inspect relevant interfaces and shared structures.
- Check that implementation matches the task specification.
- Verify that required tests exist.
- Focus exclusively on changed code and relevant dependencies. Do not review unchanged code unless a concrete integration issue requires it.

### 11.3 Integrate in dependency order

Integrate completed branches into the Lead integration branch, never directly into `main`. Use this sequence (adapt to actual task dependencies):

1. Shared interfaces and contracts.
2. Independent server implementation.
3. Client implementation.
4. Network integration.
5. Documentation and remaining supporting work.

Integrate one branch at a time. Do not discard valid work, rewrite shared history, or use destructive Git operations.

### 11.4 Validation strategy

After each branch:

- Check merge conflicts.
- Compile affected components.
- Run relevant targeted tests.

After all branches are integrated:

- Run the complete canonical validation suite (`./scripts/check.sh`).
- Perform required integration and browser tests.
- Verify all milestone acceptance criteria.

Do not run the entire test suite repeatedly when only a localized change has been made. Never skip validation to improve speed.

### 11.5 Conflict handling

When conflicts occur:

1. Identify the actual conflicting files.
2. Determine which task owns each change.
3. Preserve both implementations when compatible.
4. Reconcile interfaces against the agreed architecture.
5. Ask the relevant subagent for assistance when a conflict cannot be safely resolved.

Do not introduce new architecture merely to make a merge easier.

### 11.6 Anti-loop rule

For every integration problem:

1. Identify the specific failure.
2. Inspect only the relevant code and diff.
3. Choose a correction.
4. Apply it.
5. Validate the correction.

Maximum two unsuccessful attempts using the same approach. Change strategy or report the blocker. Do not repeatedly read the same files or reconsider already-established decisions.

### 11.7 Rate Limit Retry (HTTP 429)

When a subagent or command fails with HTTP 429 (provider rate limit):

1. Wait at least 15 seconds.
2. Re-launch the same subagent or re-run the same command.
3. Repeat until success or until 20 total attempts have been made.
4. If all 20 attempts fail with HTTP 429, stop and report the blocker to the Lead — do not continue retrying indefinitely.
5. Document each attempt and its result in `docs/PROJECT_STATUS.md`.

Do not sleep or poll between attempts beyond the 15-second wait; the system will notify you when a subagent completes or fails.

### 11.8 Integration progress reporting

Maintain a compact integration ledger:

| Task | Review | Integration | Tests |
|---|---|---|---|
| TASK-001 | Pending | Pending | Pending |
| TASK-002 | Pending | Pending | Pending |

Update it when status changes. If integration takes substantially longer than implementation, identify the specific cause rather than continuing an unexplained investigation.

### 11.9 Final principle

Your responsibility is to integrate independently completed work, not to reimplement it. Prefer reviewing Git diffs over rereading entire repositories. Prefer agreed interfaces over redesigning working implementations. Prefer targeted validation during integration and complete validation at the end. Preserve correctness, but eliminate unnecessary investigation and repetitive work.

## 13. File reading discipline

For source files under 300 lines, read the entire file before making modifications. Do not read individual line ranges in isolation when the full file is small enough to read at once. Read the complete file, its tests, and relevant callers before modifying code. This prevents incomplete context and incomplete edits.

## 14. Priority of instructions

When instructions conflict, apply this order:

1. Explicit user decisions and constraints.
2. Root `AGENTS.md`.
3. Current approved project architecture and ADRs.
4. Relevant subsystem documentation.
5. Individual task specifications.
6. Agent assumptions and preferences.

If a genuine conflict remains, stop the affected work, document the conflict in the task/status record, and ask only the necessary question.

## 12. File operation policy

Use native file-operation tools over shell commands or custom scripts for inspecting, creating, or modifying project files.

**Reading files:** Use `read` for routine source-code inspection. For files under 300 lines, read the entire file. For larger files, read relevant sections. Use `grep` first when searching for a specific symbol or implementation. Do not use `cat`, `head`, `tail`, or `sed` for routine file inspection.

**Small modifications:** Use `edit` for localized changes. Read the current file first, find the exact text to replace with sufficient surrounding context to make it unique, apply only the intended replacement, and verify with `read` and `git diff`.

**Structural modifications:** Use `apply_patch` for adding or removing functions, modifying structs/enums, changing multiple related code blocks, refactoring, adding tests, updating imports across files. Read affected files first, construct a contextual patch using existing lines as anchors, preserve unrelated code, apply the smallest reasonable patch, verify with `read`, inspect the final git diff.

**Creating new files:** Use `write` for new source files, test files, documentation files, task specifications, configuration files. Read any existing file first if it already exists, confirm naming conventions and project structure, write complete intended content, then read back and verify.

**Executing commands:** Use `bash` for git operations (status, diff, log, branch, worktree, merge), cargo commands (fmt, clippy, test, build), npm commands (run format, lint, test, build), and other build/test commands.

**Scripted modifications:** Python or shell scripts are permitted for genuine batch transformations (updating many generated files, deterministic bulk transformations, processing structured data). Read the current file first, define the exact expected source content, assert the expected number of matches, apply only after validation, verify the resulting content, inspect the git diff. Never use character-index slicing as the normal method of modifying source code.

**Verification:** After every modification: read the modified file, run `git diff --check` for whitespace errors, inspect `git diff` for unintended changes, run relevant formatters/linters, run affected tests, run broader validation when required by the task.

## 15. Never

- Invent successful test, build, deployment, or release results.
- Commit directly to `main` as a task agent.
- Force-push, rewrite shared history, or run destructive Git commands without explicit authorization.
- Deploy to production or publicly ship without explicit project-owner authorization.
- Disable/weaken/delete tests to get a green build.
- Modify another agent's uncommitted work or shared worktree.
- Document unverified behavior as implemented.

## Key references

- Execution ledger: `docs/PROJECT_STATUS.md`
- Task template: `docs/tasks/TEMPLATE.md`
- Testing (canonical): `docs/TESTING.md`
- Workflow: `docs/AGENT_WORKFLOW.md`
- Git/worktrees: `docs/GIT_WORKFLOW.md`
- Architecture decisions: `docs/decisions/`
- Simulation timing/contract: `docs/SIMULATION.md` (ADR-0006 fixed 120 Hz baseline)
