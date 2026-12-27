# Combat UI & Audio — client/src/combat

This directory implements **CLIENT-002 — Combat UI and Audio** for SLUGGER Phase 2.

## Files

- `ui.ts` — Health HUD, weapon selection indicator, crosshair with server-confirmed hit feedback.
- `audio.ts` — Web Audio API synthesised sound feedback (railgun/nailgun fire & hits, damage, death, respawn, pickup).
- `hud.ts` — HUD composition: wires health HUD, weapon selection, crosshair and audio together.
- `README.md` — this file.

## Design principles

- **Client never decides authoritative outcomes.** Hit, damage, health and knockback are server-authoritative. The UI only reflects confirmed events (`ShotResult`, `DamageEvent`, `DeathEvent`, `RespawnEvent`, `PickupEvent`).
- **Crosshair hit feedback only after server confirmation.** The crosshair turns red on `ShotResult.hit === true` and never on client prediction.
- **Health HUD supports accumulated health above 100 HP.** Health is uncapped; the bar can exceed 100% width and the value displays correctly over 100. Colour shifts: green (>100), off-white (50–100), yellow (<50), red (critical/dead).
- **Railgun damage = 100 HP** → kill feedback. **Nailgun damage = 5 HP** → wound feedback.
- **All sound is Web Audio API**, synthesised from oscillators and noise (no external assets).

## Audio

`createCombatAudio()` returns `CombatAudio` with:

- `playRailgunFire()` — charge sweep + zap
- `playRailgunHit(isKill)` — impact thud + noise, kill adds descending double hit
- `playNailgunFire()` — quick mechanical click
- `playNailgunHit()` — light ping + noise
- `playDamageTaken()` — low descending warning tone
- `playDeath()` — long low rumble
- `playRespawn()` — ascending arpeggio
- `playPickup()` — bright chime

The `AudioContext` is created lazily and resumed on first use (browser gesture requirement).

## HUD

`createCombatHUD(container)` returns `CombatHUD`:

- `setHealth(health)` — displays accumulated health (uncapped)
- `onDamageEvent(event)` — applies authoritative damage: health update, colour, kill/wound feedback, audio
- `onShotResult(event)` — crosshair hit feedback only after server confirmation
- `onDeathEvent()`, `onRespawnEvent()`, `onPickupEvent()` — audio feedback
- `setWeapon(weaponId)` — weapon selection indicator
- `destroy()` — releases all DOM and audio resources

## Integration

`client/src/main.ts` instantiates the combat HUD, binds weapon selection/fire input, routes network combat events to the HUD, and feeds cosmetic railgun beam / nailgun projectile / hit-effect data to the renderer.

## Network

Combat messages travel through `client/src/network/combat.ts` over the same WebSocket (`GameSocket`). The client sends `weaponSelect` / `fireCommand` intentions and receives `shotResult` / `damageEvent` / `deathEvent` / `respawnEvent` / `pickupEvent` events.

## Testing

Unit tests cover HUD state transitions, audio instantiation/destruction, and combat network message routing. Run `npm --prefix client run test`.
