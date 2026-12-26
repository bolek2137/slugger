# Git and Worktree Workflow

## Goals
Isolate concurrent agents and prevent shared-working-tree collisions. Use Git worktrees by default.

## Branches
- `main`: integrated, tested and buildable.
- `work/<area>-<task-id>-<short-name>`: task branch.
- `release/<version>`: optional short-lived release stabilization branch if needed.

Examples:
- `work/renderer-001-bootstrap`
- `work/simulation-002-bounce-physics`
- `work/network-003-snapshots`

## Worktree rules
- One task/agent checkout per worktree.
- Never have two agents editing the same worktree.
- Agents must inspect branch, HEAD and `git status` before work.
- Do not switch branches in another agent's worktree.
- Do not delete a worktree containing uncommitted work.
- Use HTTPS remotes unless the project owner changes that convention.

Example:
```bash
git worktree add ../slugger-renderer \
  -b work/renderer-001-bootstrap main
```

## Commit rules
- Commit focused, task-related changes.
- Use descriptive messages, preferably `<area>: <imperative summary>`.
- Do not commit secrets, local config, build outputs or unrelated files.
- Do not amend/rewrite shared commits after publication.
- No force pushes.
- Task agents do not commit directly to `main`.

## Integration
The coordinator/integrator may merge autonomously when:
1. Task acceptance criteria are met.
2. Required checks pass.
3. Diff is reviewed.
4. No unresolved ownership conflict exists.
5. Main-branch regression checks pass after integration.

If `main` has advanced, rebase/merge the task branch in its own worktree and rerun checks. Never rewrite another agent's checkout.

## Main branch
`main` must remain buildable and tested. If an integration breaks it, prioritize repair or revert before starting unrelated integration work.

## Destructive operations
Do not run `reset --hard`, force-push, rewrite shared history or delete unmerged work without explicit authorization.
