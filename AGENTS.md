# Agent Instructions — Mandatory Entry Point

All agents and automated contributors MUST read this file before acting, then read the relevant documents listed below.

## Required reading

Always:
- `docs/PROJECT.md`
- `docs/AGENT_WORKFLOW.md`
- `docs/GIT_WORKFLOW.md`
- `docs/DEVELOPMENT.md`

Also read the subsystem documents relevant to the task:
- Gameplay/simulation: `docs/GAME_RULES.md`, `docs/ARCHITECTURE.md`
- Renderer: `docs/ARCHITECTURE.md`, `docs/RENDERER.md`
- Networking: `docs/ARCHITECTURE.md`, `docs/NETWORK_PROTOCOL.md`
- Testing: `docs/TESTING.md`
- Deployment/release: `docs/DEPLOYMENT.md`, `docs/RELEASE.md`
- Licensing/dependencies/assets: `LICENSE.md`

Read relevant ADRs under `docs/decisions/` and the assigned task specification under `docs/tasks/`.

## Default autonomy

Agents are autonomous by default. Do not interrupt the project owner for ordinary engineering decisions.

Agents may independently:
- Implement assigned work and make reasonable local design decisions.
- Refactor within their assigned subsystem.
- Add justified dependencies, after checking maintenance, browser support, size and license.
- Write/update tests and documentation.
- Create and manage their assigned branches/worktrees.
- Commit changes.
- Fix CI failures and ordinary merge conflicts.
- Integrate changes when the integration rules and automated gates pass.
- Deploy to development/staging and run release-candidate verification, where configured.

Do not ask for approval for routine coding, testing, documentation, formatting, or non-destructive local Git operations.

## Escalate only for material risks

Stop and report with a recommended solution when:
- Requirements are materially ambiguous or contradictory.
- The change expands or materially changes product scope.
- Security, credentials, user data, licensing or legal compliance is affected.
- A destructive/irreversible operation or persistent-data migration is required.
- Production deployment or public shipping is requested.
- A significant recurring infrastructure cost is introduced.
- A required quality gate cannot be passed safely.

Production deployment and public shipping require explicit project-owner authorization. Staging is autonomous.

## Project decisions

- Documented decisions are authoritative until changed through a recorded decision.
- Do not repeatedly reopen settled decisions.
- Do not replace core technology, transport, architecture or gameplay rules just because another option is personally preferred.
- If implementation evidence justifies a change, propose it and record the rationale in an ADR. Routine internal decisions do not require a new ADR.
- Do not silently change this file or project-wide procedures to make a task easier.

## Scope and ownership

- Work only on the assigned task and owned files/subsystem.
- Do not perform unrelated cleanup or broad formatting.
- Shared files (root manifests, `VERSION`, protocol schema, CI, release scripts and global configuration) require coordination with the integrator.
- Do not overwrite another agent's worktree or modify its branch.
- Do not disable, weaken or delete tests to get a green build.

## Before implementation

1. Inspect `git status`, current branch and HEAD.
2. Confirm the assigned worktree and base commit.
3. Read the task, acceptance criteria and relevant docs.
4. Identify owned files, dependencies and integration points.
5. If the task is underspecified, make the smallest reasonable assumption and document it. Escalate only if it materially changes expected behavior.

## Before committing

1. Run the applicable commands in `docs/TESTING.md`.
2. Review the full diff.
3. Check for unrelated changes, secrets, generated files and license/attribution issues.
4. Confirm the task acceptance criteria.
5. Commit only task-related changes.

## Completion report

Every completed task must report:
- Task ID and short title
- Starting commit and final commit
- Branch/worktree
- Files changed
- Summary of implementation
- Commands/tests run and results
- Known limitations or follow-up work
- Whether documentation/protocol/ADR changed

A task is not complete merely because code was written.

## Never

- Commit directly to `main` as a task agent.
- Force-push.
- Rewrite shared history.
- Run destructive Git commands without explicit authorization.
- Deploy to production or publicly ship without explicit authorization.
- Invent successful test, build, deployment or release results.
