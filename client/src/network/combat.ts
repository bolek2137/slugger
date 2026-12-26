/** Combat network layer for SLUGGER Phase 2.
 *
 * Wraps the `GameSocket` WebSocket transport to provide combat-specific
 * send/receive over the versioned protocol. The client sends weapon
 * selection and fire command intentions; the server broadcasts
 * authoritative shot results, damage events, deaths, respawns and pickups.
 *
 * The client never decides authoritative hit, damage, health or knockback.
 * It only relays intentions and renders the events the server confirms.
 */

import type { GameSocket } from './socket';
import type {
  DamageEvent,
  DeathEvent,
  PickupEvent,
  RespawnEvent,
  ShotResult,
  Vec3,
  WeaponId,
} from '../game/contract';

export interface CombatNetwork {
  /** Client -> server: select the active weapon. */
  sendWeaponSelection(weaponId: WeaponId): void;
  /** Client -> server: fire the selected weapon (sequence managed internally). */
  sendFireCommand(
    weaponId: WeaponId,
    aimDirection: Vec3,
    viewTick: number,
  ): void;
  /** Server -> client: confirmed shot result (hit/miss + target). */
  onShotResult(handler: (event: ShotResult) => void): void;
  /** Server -> client: authoritative damage event. */
  onDamageEvent(handler: (event: DamageEvent) => void): void;
  /** Server -> client: player death. */
  onDeathEvent(handler: (event: DeathEvent) => void): void;
  /** Server -> client: player respawn. */
  onRespawnEvent(handler: (event: RespawnEvent) => void): void;
  /** Server -> client: health pickup collected. */
  onPickupEvent(handler: (event: PickupEvent) => void): void;
  /** Socket callbacks to forward combat messages into this network. Pass these
   *  to the `GameSocket` constructor alongside the other callbacks. */
  readonly socketCallbacks: {
    onShotResult: (event: ShotResult) => void;
    onDamageEvent: (event: DamageEvent) => void;
    onDeathEvent: (event: DeathEvent) => void;
    onRespawnEvent: (event: RespawnEvent) => void;
    onPickupEvent: (event: PickupEvent) => void;
  };
  /** Bind a `GameSocket` so send methods can transmit over WebSocket. */
  bind(socket: GameSocket): void;
  /** Remove all handlers and detach from the socket. */
  destroy(): void;
}

/** Creates a combat network. Call `bind(socket)` before sending. */
export function createCombatNetwork(): CombatNetwork {
  const shotResultHandlers = new Set<(event: ShotResult) => void>();
  const damageEventHandlers = new Set<(event: DamageEvent) => void>();
  const deathEventHandlers = new Set<(event: DeathEvent) => void>();
  const respawnEventHandlers = new Set<(event: RespawnEvent) => void>();
  const pickupEventHandlers = new Set<(event: PickupEvent) => void>();

  let fireSequence = 0;
  let socket: GameSocket | null = null;

  const dispatchShotResult = (event: ShotResult): void => {
    for (const handler of shotResultHandlers) {
      handler(event);
    }
  };
  const dispatchDamageEvent = (event: DamageEvent): void => {
    for (const handler of damageEventHandlers) {
      handler(event);
    }
  };
  const dispatchDeathEvent = (event: DeathEvent): void => {
    for (const handler of deathEventHandlers) {
      handler(event);
    }
  };
  const dispatchRespawnEvent = (event: RespawnEvent): void => {
    for (const handler of respawnEventHandlers) {
      handler(event);
    }
  };
  const dispatchPickupEvent = (event: PickupEvent): void => {
    for (const handler of pickupEventHandlers) {
      handler(event);
    }
  };

  const socketCallbacks = {
    onShotResult: dispatchShotResult,
    onDamageEvent: dispatchDamageEvent,
    onDeathEvent: dispatchDeathEvent,
    onRespawnEvent: dispatchRespawnEvent,
    onPickupEvent: dispatchPickupEvent,
  };

  return {
    sendWeaponSelection(weaponId: WeaponId): void {
      if (!socket) {
        throw new Error('combat network is not bound to a socket');
      }
      socket.sendWeaponSelection(weaponId);
    },

    sendFireCommand(
      weaponId: WeaponId,
      aimDirection: Vec3,
      viewTick: number,
    ): void {
      if (!socket) {
        throw new Error('combat network is not bound to a socket');
      }
      fireSequence += 1;
      socket.sendFireCommand(fireSequence, weaponId, aimDirection, viewTick);
    },

    onShotResult(handler: (event: ShotResult) => void): void {
      shotResultHandlers.add(handler);
    },

    onDamageEvent(handler: (event: DamageEvent) => void): void {
      damageEventHandlers.add(handler);
    },

    onDeathEvent(handler: (event: DeathEvent) => void): void {
      deathEventHandlers.add(handler);
    },

    onRespawnEvent(handler: (event: RespawnEvent) => void): void {
      respawnEventHandlers.add(handler);
    },

    onPickupEvent(handler: (event: PickupEvent) => void): void {
      pickupEventHandlers.add(handler);
    },

    get socketCallbacks() {
      return socketCallbacks;
    },

    bind(socketArg: GameSocket): void {
      socket = socketArg;
    },

    destroy(): void {
      shotResultHandlers.clear();
      damageEventHandlers.clear();
      deathEventHandlers.clear();
      respawnEventHandlers.clear();
      pickupEventHandlers.clear();
      socket = null;
      fireSequence = 0;
    },
  };
}
