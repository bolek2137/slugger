# Game Rules — MVP

This document is the gameplay contract. Implementations and tests must follow it.

## Players and movement

- Player is represented as a sphere with radius 0.75 m.
- Players walk on the arena floor using conventional WASD ground movement.
- WASD accelerates the player; ground friction brings the player to a complete
  stop when no input is held (there is no minimum speed).
- Mouse 2 (right button) triggers a single jump when the player is grounded.
  Holding Mouse 2 does not cause repeated jumps; the button must be released
  and pressed again.
- Jump apex is 3.2 m with gravity 44 m/s² (20% lower than the previous 55).
  The 2.7 m cover blocks are low enough that a 2.8 m jump would clear them.
- Landing stops downward motion cleanly (no bounce). Ceiling collision stops
  upward movement. Wall collision reflects with configurable restitution.
- Active players cannot overlap horizontally. The server separates overlapping
  players deterministically using the player radius; sleeping/dead players do
  not participate in player collision.
- The live arena contains three 2.7 m tall rectangular dark-green metal cover
  blocks with outlined edges. They block movement, railgun beams and nailgun
  projectiles; players cannot walk or shoot through them, and can jump onto
  their tops.
- Maximum walking speed is 7.2 m/s, with matching 48 m/s² steering and ground
  friction (20% faster than the previous 6 m/s / 40 m/s² tuning).
- Movement speed, acceleration, air control, friction, and jump velocity are
  all configurable tuning values.
- Exact arena dimensions, player radius, acceleration/control strength, and
  speed limits are tuning values to be specified in a gameplay constants file
  and tuned through playtests. Do not invent conflicting values in separate
  subsystems.

## Health and death

- Normal spawn/respawn health: exactly 100 HP.
- Health pickups restore exactly 1 HP; health accumulates without an artificial maximum cap.
- Death occurs when health reaches zero or below.
- On death, player automatically respawns at a randomly selected valid spawn point.
- Respawn health: 100 HP.
- Dead/sleeping players cannot fire weapons.
- Server owns health, death and respawn state.

## Health pickups

- Restore exactly 1 HP.
- Health accumulates without an artificial maximum cap.
- Spawn relatively rarely at random valid positions.
- Spawn/despawn and pickup collection are server-authoritative.
- Spawn interval/count and pickup lifetime are tuning values to be selected and documented centrally.

## Players and hitboxes

- Player collision uses separate head and body server-authoritative hitboxes.
- Head hitbox: sphere, radius 0.30 m, centred at feet Y + 1.45 m.
- Body hitbox: sphere, radius 0.75 m, centred at feet Y + 0.90 m.
- Head hitbox is strictly above the torso and smaller than the body hitbox.
- Hitboxes are computed from the authoritative player position; they follow player movement including walking, jumping, and airborne states.
- Sleeping and dead players have no active hitboxes and cannot be hit.
- The client never decides authoritative hitbox positions or dimensions; these are computed server-authoritatively.

## Railgun

- Selected with key `1`.
- Fires immediately on click while the player is active and not in post-shot recovery; there is no charge delay.
- Post-shot recovery duration: 3 seconds (`RAILGUN_RECOVERY_MS = 3000`, authoritative tick-based timing at 120 Hz; 360 ticks). Recovery starts on confirmed fire and blocks firing until complete.
- Left mouse button is the fire control.
- The shot is an instantaneous hitscan beam, not a physical slug.
- Server validates active lifecycle, recovery completion, and firing eligibility.
- Server performs the hit test using server-authoritative head/body hitboxes.
- Damage: 100 HP (instant death at full health).
- Confirmed hit causes a small trajectory-changing knockback/disruption.
- Arena walls block the beam.
- First valid collision along the beam wins. Head takes priority over body when both overlap.
- Client renders the authoritative railgun beam trace from server shot events (1.0 s fade, cosmetic only); confirmed hit feedback comes from the server. The trace starts on the server-authoritative eye/aim line, not at the player's feet. The local shooter also gets immediate predicted beam/audio feedback, which is reconciled to the authoritative trace; this never decides hits or damage.

## Nailgun

- Selected with key `2`.
- Fires 4 projectiles per second.
- Projectiles are simulated and collision-tested by the server using swept collision (segment-vs-hitbox) to prevent tunneling.
- Hit damage: 5 HP (body), 30 HP (headshot).
- Hit location is determined by which hitbox (head or body) the projectile's swept segment intersects first.
- Nailgun hits do not change target trajectory.
- Projectile speed: 30 m/s, lifetime: 2 s, max range: 60 m, collision radius: 0.15 m.
- Projectiles spawn on the same authoritative eye/aim line as the railgun, with no muzzle offset; all weapons share the same path.
- Projectiles use world-space velocity from the generic firing-time snapshot. Shooter velocity is not added, so a strafing player's projectile does not track the player model.
- Client cosmetic projectiles stop at cover using the same padded box semantics as the server; they never pass through visible cover.
- Firing faster than the cadence is rejected without disconnecting the client.

## Controls

- WASD: ground movement (walk).
- Mouse 2 (right button): jump (one jump per press, only when grounded).
- Space: wake/respawn (sleeping or dead only; does nothing while active).
- Mouse: aim.
- Left mouse button: fire.
- `1`: railgun.
- `2`: nailgun.

## Feedback and HUD

- Health displayed at bottom of HUD.
- Simple crosshair.
- Crosshair changes on server-confirmed hit.
- Railgun shot and confirmed hit sounds. The discharge sound is triggered by the same server-confirmed `shotResult` event that spawns the beam; rejected clicks do not play it.
- Confirmed hit sound: short, distinctive cracking sound.
- Confirmed headshot hit: cosmetic bone-crunch sound on the client, synthesised
  from Web Audio API oscillators and noise (no external assets). The sound plays
  only when the server confirms a headshot via `DamageEvent.hitLocation =
  'head'`; it never plays on body hits or on client-side prediction. Sound is
  purely cosmetic — the server decides all authoritative outcomes.
- No elaborate weapon model or animation required.

## Open decisions

Track unresolved values in task specs or `docs/decisions/`; do not let agents independently invent inconsistent rules:
- Railgun charge input semantics.
- Nailgun damage.
- Arena dimensions and player radius.
- Movement acceleration/control and bounce parameters.
- Simulation tick rate and snapshot rate.
- Pickup spawn rate/lifetime.
- Nailgun projectile speed/lifetime/range.
- Exact knockback magnitude.
