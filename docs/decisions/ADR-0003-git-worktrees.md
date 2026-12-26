# ADR-0003: Isolated Git worktrees for concurrent agents

- Status: Accepted
- Date: 2026-12-26

## Decision
Use a separate Git worktree and task branch for each concurrently active agent/task. Integrate through a coordinator.

## Rationale
Prevent shared working-tree collisions and make concurrent work reviewable.

## Consequences
- One task/agent per worktree.
- Task branches never commit directly to main.
- Integrator may merge autonomously when checks pass.
