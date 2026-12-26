# Agent Workflow and Coordination

## Roles

### Project owner
Owns product direction, MVP scope and production/public shipping authorization. Should not be asked to approve routine coding decisions.

### Lead/coordinator agent
- Reads project instructions.
- Maintains backlog and task dependencies.
- Assigns tasks and file ownership.
- Creates/allocates isolated worktrees.
- Tracks agent progress and integration status.
- Resolves ordinary technical conflicts autonomously.
- Keeps `main` buildable.
- Ensures docs reflect implementation.

### Specialist agents
- Renderer
- Simulation/gameplay
- Networking/server
- QA/performance
- Build/release/infrastructure as needed

Roles can be combined for small tasks. Do not create agents merely for the sake of parallelism.

## Task specification

Every non-trivial task should have `docs/tasks/<TASK-ID>.md` with (see `docs/tasks/TEMPLATE.md`):
- Goal and context
- Scope and explicit non-goals
- Assigned owner/agent
- Dependencies
- Allowed/owned files
- Interface assumptions
- Acceptance criteria
- Required tests
- Expected handover

Use `docs/tasks/TEMPLATE.md`.

## Parallel work

Parallelize only when interfaces and file ownership are clear. Avoid multiple agents editing shared manifests, protocol schemas, global constants, CI or the same subsystem simultaneously.

A coordinator can prepare interface stubs/contracts before parallel implementation.

## Autonomy

Agents may implement, test, commit, fix CI and integrate when gates pass. Staging deploys and release-candidate testing are autonomous.

Escalate only for material ambiguity, scope/security/licensing/data/cost risks or production/public shipping.

## Handover format

```text
TASK: <id>
BASE_COMMIT: <sha>
FINAL_COMMIT: <sha>
BRANCH: <branch>
WORKTREE: <path>
STATUS: complete | blocked | partial

SUMMARY:
- ...

FILES:
- ...

CHECKS:
- command: PASS/FAIL (brief result)

RISKS / FOLLOW-UP:
- ...

DOCS / ADRS:
- ...
```

## Testing discipline (mandatory)

- Every task that introduces, modifies or fixes functionality MUST include appropriate tests for that functionality.
- Run targeted tests and the canonical `./scripts/check.sh` from the repository root before commit/integration; report exact commands and actual results.
- Update `docs/TESTING.md` in the same task whenever a testing procedure, command, fixture convention, browser verification process, or CI check is introduced or changed.
- Handover reports must include: tests added/modified, exact commands executed, actual results, untested behavior and rationale, documentation updated, and known regression risks.
- A task is not complete merely because code compiles or was written.

## Avoid coordination theatre

- Do not ask the owner to approve routine implementation choices.
- Do not send repeated progress pings when there is no decision needed.
- Batch genuine questions.
- If a safe, reversible default exists, use it and document it.
- Keep task reports concise and factual.
