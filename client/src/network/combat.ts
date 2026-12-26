/** Combat message encoding/decoding for the SLUGGER Phase 2 combat protocol.
 *
 * All combat messages are camelCase JSON text frames with a `type`
 * discriminator, matching the server contract in `server/src/protocol.rs`.
 * The client sends intentions only (weapon selection, fire commands); the
 * server responds with authoritative state and events. This client never
 * decides authoritative hit, damage, health or knockback.
 */

import type {
  DamageEvent,
  DeathEvent,
  PickupEvent,
  RespawnEvent,
  ShotResult,
  WeaponId,
} from '../game/contract';

/** Client combat event types dispatched by the server. */
export type ServerCombatMessage =
  ShotResult | DamageEvent | DeathEvent | RespawnEvent | PickupEvent;

const COMBAT_EVENT_TYPES = new Set([
  'shotResult',
  'damageEvent',
  'deathEvent',
  'respawnEvent',
  'pickupEvent',
]);

/** Encodes a client weapon-selection intention. */
export function encodeWeaponSelection(weaponId: WeaponId): string {
  return JSON.stringify({ type: 'weaponSelect', weaponId });
}

/** Encodes a client fire-command intention. */
export function encodeFireCommand(
  sequence: number,
  weaponId: WeaponId,
  aimDirection: { x: number; y: number; z: number },
  viewTick: number,
): string {
  return JSON.stringify({
    type: 'fireCommand',
    sequence,
    weaponId,
    aimDirection,
    viewTick,
  });
}

/** Returns `true` when a parsed server message is a combat event. */
export function isServerCombatEvent(
  value: unknown,
): value is ServerCombatMessage {
  return (
    typeof value === 'object' &&
    value !== null &&
    'type' in value &&
    typeof (value as Record<string, unknown>).type === 'string' &&
    COMBAT_EVENT_TYPES.has(
      (value as Record<string, unknown>).type as ServerCombatMessage['type'],
    )
  );
}

/** Decodes a server combat event, or `null` when the message is not one. */
export function decodeServerCombatEvent(
  value: unknown,
): ServerCombatMessage | null {
  return isServerCombatEvent(value) ? value : null;
}

/** Re-exported event sub-types for consumers that pattern-match by `type`. */
export type { DamageEvent, DeathEvent, PickupEvent, RespawnEvent, ShotResult };
