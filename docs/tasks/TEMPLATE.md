# TASK-ID — Short title

## Goal
What outcome should exist when this task is complete?

## Context
Relevant project behavior and existing decisions.

## Scope
- ...

## Non-goals
- ...

## Owner
Agent/role:

## Base commit
`<sha>`

## Worktree / branch
`<path>` / `<branch>`

## Dependencies
- ...

## Owned files
- ...

## Interfaces and assumptions
- ...

## Acceptance criteria
- [ ] ...
- [ ] ...

## Testing requirements (mandatory)

Every task that introduces, modifies or fixes functionality MUST include appropriate tests for that functionality. A task is not complete merely because its code compiles or the code was written.

- **Functionality to test:** list the behaviors, modules and boundaries introduced or changed.
- **Test levels:** state which unit, integration, simulation, browser, performance or regression tests are expected (see `docs/TESTING.md`).
- **Edge cases and failure conditions:** list invalid inputs, error paths, boundary values and failure modes that must be covered.
- **Exact commands to execute:** give the targeted commands plus the canonical `./scripts/check.sh` (from repository root).
- **Required regression tests:** name existing tests/suites that must continue to pass, and any new regression case that must be added to protect the change.
- **Manual verification:** if meaningful automated testing is impractical, explain why and give a repeatable manual procedure with observable pass criteria.

## Documentation requirements (mandatory)

- **Testing documentation:** specify which `docs/TESTING.md` sections must be updated (new commands, fixtures, browser checks, CI checks or procedures). Any task that introduces or changes a testing procedure MUST update `docs/TESTING.md` in the same task.
- **Other documentation:** list design docs, ADRs or task documents that must reflect the change.
- **New fixtures/scripts/CI checks:** state whether the task adds test fixtures, scripts, or requires new CI checks; CI must execute the same canonical validation suite.

## Expected completion report
Use the format in `docs/AGENT_WORKFLOW.md`. The report MUST include:
- Task ID and summary
- Files modified
- Branch, worktree, base commit, final commit
- Tests added/changed
- Exact commands executed and actual results
- Untested behavior and why it remains untested
- Documentation updated (including `docs/TESTING.md` when applicable)
- Known limitations and remaining blockers
- Clear status: implemented/compiled/unit-tested/integration-tested/browser-verified/performance-tested/production-verified as applicable
