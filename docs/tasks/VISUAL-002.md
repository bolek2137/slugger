# VISUAL-002 — Rounded Beam and Industrial Arena Materials

## Goal

Replace the oversized square railgun beam with a slimmer rounded glowing trace, and give the arena a wood floor, sheet-metal walls, and ceiling industrial lights with visible reflections and dynamic lighting.

## Scope

- Railgun beam: circular multi-segment tube, smaller core, layered glow.
- Procedural wood and sheet-metal textures generated locally (no external assets).
- Arena UV/material data and two-texture shading.
- Ceiling industrial light fixtures with emissive geometry.
- Point-light diffuse/specular lighting and floor light reflections.
- Browser visual verification and renderer/geometry tests.

## Non-goals

- Changing gameplay, hitboxes, network protocol, or server authority.
- New image assets or external texture downloads.
- Real planar/screen-space reflections; reflections are analytic material/light approximations.

## Owner

Lead / integration.

## Base commit

`da16376`.

## Worktree / branch

`/home/aiagent/slugger-visual2` / `work/visual-002-arena-materials`

## Dependencies

- FIX-010 (beam rendering path).
- Existing renderer/geometry structure.

## Owned files

- `client/src/renderer/geometry.ts`
- `client/src/renderer/materials.ts` (new)
- `client/src/renderer/gameRenderer.ts`
- renderer tests
- `docs/RENDERER.md`
- `docs/PROJECT_STATUS.md`
- this task file

## Interfaces and assumptions

- Textures are generated deterministically in code at startup.
- Existing `ARENA_VERTEX_FLOATS` consumers/tests are updated consistently.
- Lighting remains cosmetic and does not affect authoritative outcomes.

## Acceptance criteria

- [x] Railgun beam is slimmer, round rather than square, with a soft outer glow.
- [x] Floor shows wood grain/planks; walls show sheet metal.
- [x] Ceiling has visible industrial light fixtures.
- [x] Fixtures produce diffuse and specular/reflection lighting on arena surfaces.
- [x] Renderer remains usable and all canonical tests pass.
- [x] Browser verification confirms visible materials, lights, and beam.

## Testing requirements

- Geometry/material unit tests for UV/material data, fixture geometry, and deterministic texture generation.
- `npm --prefix client run typecheck`, `npm --prefix client run test`, lint/format/build.
- `./scripts/check.sh`.
- Browser screenshot/pixel verification.

## Documentation requirements

- Update `docs/RENDERER.md` with materials, lighting, and beam rendering.
- Update `docs/PROJECT_STATUS.md`.

## Expected completion report

Use the format in `docs/AGENT_WORKFLOW.md`, including branch/worktree/base/final commits, exact commands/results, and limitations.