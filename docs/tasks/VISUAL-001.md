# VISUAL-001 — Character Animation and Rendering for Walking/Jumping

## Goal

Implement client-side character animation states (idle, walking, jumping, falling, landing, death) for humanoid models, adapt the renderer for the taller arena and high jumps, and improve game feel presentation without compromising performance. Animation is cosmetic; server remains authoritative for movement.

## Context

Binding contracts: `client/src/renderer/gameRenderer.ts`, `client/src/game/contract.ts` (RenderPlayer, SampledPlayer, LifecycleState), `client/src/main.ts`, `docs/RENDERER.md`, `docs/ARCHITECTURE.md`, ADR-0001 (renderer-regl).

Current state (from code inspection):
- Players rendered as instanced spheres with `arena.playerRadius` radius
- `drawPlayer` uses `uRadius: arena.playerRadius` (0.75m)
- No character animation states
- Arena height 10m (too low for 36m jump)
- Combat effects: railgun beams, nailgun projectiles, hit flashes

Phase 3 requirements:
- Humanoid models move naturally (idle, walk, jump, fall, land, death)
- Character orientation follows movement direction
- Clear separation between active and sleeping players
- Railgun hit feedback, headshot feedback
- Death presentation (cosmetic)
- Pickup visibility
- Scoreboard readability
- Health display above 100 HP
- Crosshair feedback
- WebGL2 + regl, no expensive effects

## Scope

- Character animation states driven by sampled player velocity and lifecycle
- Walking animation (bob based on velocity)
- Jump/fall animation (pose based on vertical velocity)
- Landing feedback (brief visual cue)
- Character orientation toward movement direction
- Sleeping player visual distinction (translucent, different color, or pose)
- Railgun hit feedback (existing beam + hit effect)
- Headshot feedback (distinctive from body hit)
- Death presentation (cosmetic ragdoll-like effect, not physics)
- Arena renderer updated for taller arena (height from MOVEMENT-001)
- Health display above 100 HP
- Crosshair feedback on hit
- Lightweight, cartoon-like aesthetic
- Instanced rendering where beneficial

## Non-goals

- Skeletal animation system
- Ragdoll physics simulation
- Photorealism or volumetric lighting
- Expensive post-processing
- Complex particle systems
- Server-side animation (cosmetic only)

## Owner

TypeScript client agent (renderer and animation)

## Base commit

`main` commit `4e6a098`

## Worktree / branch

`/home/aiagent/slugger-visual` / `work/client-005-visual`

## Dependencies

- `main` at `4e6a098`
- MOVEMENT-001 (defines grounded/airborne states, jump velocity, arena height)
- CAMERA-001 (camera follows character — renderer needs to match)
- CHARACTER-001 (humanoid model — if not done, VISUAL-001 works with spheres and upgrades later)

## Owned files

Client:
- `client/src/renderer/gameRenderer.ts` (animation states, arena height, hit effects)
- `client/src/renderer/geometry.ts` (if new geometry needed for humanoid)
- `client/src/main.ts` (animation state passed to renderer)
- `client/src/combat/audio.ts` (if jump/landing sounds)
- `client/src/combat/hud.ts` (health above 100, scoreboard)

Do not edit:
- `server/` (server movement owned by MOVEMENT-001)
- `client/src/network/` (networking owned by NETWORK-003)
- `client/src/combat/ui.ts` (combat UI owned by CLIENT-002)

## Interfaces and assumptions

- `RenderPlayer` may gain `animationState` field or renderer derives it from velocity/lifecycle
- Animation states: idle, walking, jumping, falling, landing, dead, sleeping
- Animation is derived from `SampledPlayer.velocity` and `lifecycle`
- Landing state is transient (one frame or brief duration after grounded transition)
- Sleeping players visually distinct from active players
- Health > 100 shown differently (e.g., different color or "+N" indicator)
- Arena geometry uses height from `ArenaConfig` (updated by MOVEMENT-001)

## Acceptance criteria

- [ ] Character has idle animation when stationary
- [ ] Character has walking animation when moving
- [ ] Character has jumping animation during ascent
- [ ] Character has falling animation during descent
- [ ] Character has landing feedback on ground contact
- [ ] Character has death presentation
- [ ] Character orientation follows movement direction
- [ ] Sleeping players visually distinct from active players
- [ ] Railgun hit feedback visible
- [ ] Headshot feedback distinct from body hit
- [ ] Health above 100 HP displayed
- [ ] Crosshair feedback on server-confirmed hit
- [ ] Arena renders at new height (from MOVEMENT-001)
- [ ] WebGL2 + regl, performant (no per-frame allocation)
- [ ] Chromium and Firefox verification performed

## Testing requirements (mandatory)

**Functionality to test:** animation state derivation, landing detection, sleeping visual distinction, health display above 100

**Test levels:**
- Unit tests: animation state from velocity/lifecycle, landing detection, color for sleeping vs active
- Integration tests: renderer with sampled players in different states
- Browser tests: Chromium and Firefox - animation during jump, landing feedback

**Edge cases and failure conditions:**
- Velocity exactly zero (idle)
- Small velocity (walking threshold)
- Vertical velocity positive (jumping) vs negative (falling)
- Landing immediately after jump
- Health exactly 100 vs above 100
- Sleeping player with health > 100

**Exact commands to execute:**
- `npm --prefix client run test` (client tests)
- `npm --prefix client run typecheck`
- `npm --prefix client run format:check`
- `npm --prefix client run lint`
- `npm --prefix client run build`
- `./scripts/check.sh` (full validation)

**Required regression tests:**
- All existing renderer tests continue to pass
- All existing CLIENT-002 combat UI tests continue to pass

**Manual verification:** Two real browser clients - animation, landing feedback, sleeping distinction

## Documentation requirements (mandatory)

**Testing documentation:** No new `docs/TESTING.md` commands required

**Other documentation:**
- `docs/RENDERER.md` — animation states, arena height
- `docs/ARCHITECTURE.md` — renderer animation pipeline

**New fixtures/scripts/CI checks:** No new CI checks required

## Expected completion report

Use the format in `docs/AGENT_WORKFLOW.md`. The report MUST include:
- Task ID and summary
- Files modified
- Branch, worktree, base commit, final commit
- Tests added/changed
- Exact commands executed and actual results
- Untested behavior and why it remains untested
- Documentation updated
- Known limitations and remaining blockers
- Clear status: implemented/compiled/unit-tested/integration-tested/browser-verified/performance-tested/production-verified as applicable