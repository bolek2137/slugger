# VISUAL-003 — Humanoid Model Polish

## Goal

Make player humanoids look less blocky and more readable while keeping the server-authoritative hitboxes and gameplay unchanged.

## Scope

- Replace the six-cube model with a multi-part humanoid: torso, pelvis, shoulders, neck, head, visor, upper/lower arms, hands, thighs, shins, and boots.
- Use smooth ellipsoid geometry for head/limbs/hands and boxes for armor/boots.
- Add per-part team shading, skin tones, dark boots/visor, and movement-facing orientation.
- Preserve animation states and hitbox debug rendering.
- Add focused geometry/part tests and browser verification.

## Non-goals

- Changing server hitboxes, damage, movement, or protocol.
- Skeletal animation or external model/texture assets.
- New gameplay abilities.

## Owner

Lead / integration.

## Base commit

`dee72c9`.

## Worktree / branch

`/home/aiagent/slugger-humanoid` / `work/visual-003-humanoid-polish`

## Dependencies

- CHARACTER-001 (original humanoid renderer).
- FIX-012 (merged base).

## Owned files

- `client/src/renderer/humanoid.ts`
- `client/src/renderer/humanoid.test.ts` (new)
- `docs/RENDERER.md`
- `docs/PROJECT_STATUS.md`
- this task file

## Interfaces and assumptions

- The model remains cosmetic; server hitboxes stay at their existing positions/dimensions.
- No external assets; geometry and colors are generated in code.
- Draw calls remain bounded and compatible with the existing renderer.

## Acceptance criteria

- [x] Humanoid has a clearly more detailed silhouette than the six-cube model.
- [x] Head/limbs use smooth ellipsoid geometry; armor and boots remain structured.
- [x] Team colors remain readable while body parts have shading variation.
- [x] Models face their movement direction and preserve existing animation states.
- [x] Hitbox visualization still works.
- [x] Client tests and canonical `./scripts/check.sh` pass.
- [x] Browser verification shows the new model without console errors.

## Testing requirements

- Add unit tests for body-part definitions and geometry.
- Run `npm --prefix client run typecheck`, `npm --prefix client run test`, lint/format/build.
- Run `./scripts/check.sh`.
- Browser screenshot/pixel verification.

## Documentation requirements

- Update `docs/RENDERER.md` with the new model/rendering approach.
- Update `docs/PROJECT_STATUS.md`.

## Expected completion report

Use the format in `docs/AGENT_WORKFLOW.md`, including branch/worktree/base/final commits, exact commands/results, and limitations.