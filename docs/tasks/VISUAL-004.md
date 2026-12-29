# VISUAL-004 — Model Detail, Grounding, Walk Cycle and In-Game Scoreboard

## Goal

Improve the cosmetic humanoid presentation: add eyes and a clearer neck, keep feet on the arena floor, animate legs while walking, and render the scoreboard inside the WebGL game frame instead of HTML.

## Context

The humanoid already has a visor, neck and multi-part limbs, but the legs end at the player origin (0.75 m above the floor) and remain static while walking. A previous HTML scoreboard was removed from `index.html`; the desired scoreboard must be rendered in-game.

## Scope

- Add eyes and refine neck geometry.
- Extend/reposition leg and boot parts so boots touch the floor without changing authoritative hitboxes.
- Add a procedural walk cycle for legs/arms with smoothed transitions.
- Add a WebGL-rendered scoreboard overlay using an offscreen canvas texture (no DOM scoreboard).
- Add focused tests and browser verification.

## Non-goals

- Changing server hitboxes, damage, movement, protocol or simulation.
- Skeletal animation or external assets.
- Fixing the reported third-player join issue (tracked separately).

## Owner

Lead / integration.

## Base commit

`0342abc`. Branch commit `4cd618c`; integrated at merge commit `5b55866`; released as 0.32.0 at `c259c3c`.

## Worktree / branch

`/home/aiagent/slugger-polish` / `work/visual-004-game-polish`.

## Dependencies

- VISUAL-003 humanoid renderer.
- FIX-013 frame pacing (presentation delta and FPS diagnostics).

## Owned files

- `client/index.html`
- `client/src/main.ts`
- `client/src/game/contract.ts`
- `client/src/renderer/humanoid.ts`
- `client/src/renderer/humanoid.test.ts`
- `client/src/renderer/gameRenderer.ts`
- `client/src/renderer/scoreboard.ts` (new)
- `client/src/renderer/scoreboard.test.ts` (new)
- `docs/RENDERER.md`, `docs/TESTING.md`, `docs/PROJECT_STATUS.md`
- this task file

## Interfaces and assumptions

- The model remains cosmetic; server-authoritative hitboxes and their debug rendering are unchanged.
- The scoreboard is rasterized to an offscreen canvas and composited as a WebGL quad; no HTML scoreboard element is used.
- Walk animation uses presentation time only and never affects gameplay.

## Acceptance criteria

- [x] Eyes are visible on the front of the head and the neck is clearly defined.
- [x] Boots touch the floor at the player's ground height.
- [x] Legs and arms animate while walking and smoothly return to idle.
- [x] Scoreboard appears inside the game frame with names/scores and local highlight.
- [x] No HTML scoreboard is required.
- [x] Client tests, typecheck, lint, format and build pass.
- [x] `./scripts/check.sh` passes.
- [x] Browser verification shows the model and scoreboard with no console errors.

## Testing requirements

- **Functionality to test:** eye/neck parts, boot grounding, walk offsets/idle transitions, scoreboard row model/signature.
- **Test levels:** Vitest unit tests, canonical validation, Playwright browser verification.
- **Edge cases:** idle blend, opposite limb phases, row cap, score/name changes.
- **Exact commands:** `npm --prefix client run test`, `npm --prefix client run typecheck`, `npm --prefix client run lint`, `npm --prefix client run format:check`, `npm --prefix client run build`, `./scripts/check.sh`.
- **Required regressions:** existing client tests must remain green.
- **Manual verification:** screenshot the model from multiple angles, walk to observe leg motion, and confirm the in-game scoreboard updates.

## Documentation requirements

- Update `docs/RENDERER.md` with grounding, eyes/neck, walk animation and in-game scoreboard.
- Update `docs/TESTING.md` with new tests and browser checks.
- Update `docs/PROJECT_STATUS.md`.

## Expected completion report

Use `docs/AGENT_WORKFLOW.md` format with branch/worktree/base/final commits, exact commands/results and limitations.