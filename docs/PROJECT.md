# Project Definition

## Identity

- Product: **SLUGGER**
- Repository name: `slugger`
- Planned URL: `https://blaze.pl/slugger` (verify routing/domain configuration before public release)
- Initial product version: `0.1.0`
- License: GNU AGPL-3.0-or-later for original code.

## Product concept

A browser-based multiplayer 3D arena shooter. Players are continuously bouncing balls in a large, enclosed square arena. Movement retains momentum; directional input provides limited trajectory control. Players must anticipate movement and lead shots.

The MVP is deliberately small, readable and competitive. It is not a platforming game.

## MVP scope

- One large, square, enclosed room.
- Two-player match initially; architecture should not hard-code a two-player limit.
- Players represented by simple balls.
- Continuous bouncing movement; players do not stand still.
- WASD provides limited trajectory influence while preserving momentum.
- Server-authoritative movement, collision, weapons, health and match state.
- Fixed server simulation: 120 Hz baseline (`1/120 s` fixed timestep), independent of rendering and snapshot rate (ADR-0006).
- Railgun: 2-second charge, instantaneous hitscan beam, 100 damage, trajectory-disrupting knockback.
- Nailgun: 4 projectiles per second; projectile simulation and collision are server-authoritative; no trajectory effect on hit.
- Health: maximum 100 HP.
- Health pickups spawn relatively rarely at random valid locations and restore exactly 1 HP, capped at 100.
- Death automatically respawns the player at a randomly selected valid spawn point with 100 HP.
- Left mouse button fires.
- `1` selects railgun; `2` selects nailgun.
- Basic sound for railgun firing and confirmed hits. Hit confirmation should have a distinctive short cracking sound.
- Crosshair changes on server-confirmed hit.
- Simple HUD showing health and selected weapon.
- Chromium and Firefox support.
- Voice chat is future scope and must remain independent of game transport.

## Explicitly out of MVP

- Floating platforms, void/fall deaths and Q3DM17-like level layouts.
- Multiple maps, matchmaking/ranking/progression and cosmetics.
- Voice chat integration.
- Client-side gameplay prediction.
- Complex character/weapon models, elaborate VFX, volumetric lighting or particle-heavy effects.
- ECS/game-engine adoption or a scene graph.

## Product principles

1. Fun and responsiveness before visual complexity.
2. Simple art, precise mechanics.
3. Server is the source of truth.
4. Keep the renderer and game architecture under project control.
5. Measure before optimizing; avoid speculative complexity.
6. One unified client/server release version.
7. Agents are autonomous within clear procedures and boundaries.
