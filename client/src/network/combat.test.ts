import { afterEach, describe, expect, it, vi } from 'vitest';
import type {
  DamageEvent,
  DeathEvent,
  PickupEvent,
  RespawnEvent,
  ShotResult,
} from '../game/contract';
import type { GameSocket } from './socket';

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

function makeFakeSocket(): {
  sendWeaponSelection: ReturnType<typeof vi.fn>;
  sendFireCommand: ReturnType<typeof vi.fn>;
} {
  const sendWeaponSelection = vi.fn();
  const sendFireCommand = vi.fn();
  return { sendWeaponSelection, sendFireCommand };
}

describe('combat network', () => {
  it('throws when sending before bind', async () => {
    const { createCombatNetwork } = await import('./combat');
    const network = createCombatNetwork();
    expect(() => network.sendWeaponSelection('railgun')).toThrow(
      'not bound to a socket',
    );
    network.destroy();
  });

  it('sends weapon selection and fire commands after bind', async () => {
    const { createCombatNetwork } = await import('./combat');
    const { sendWeaponSelection, sendFireCommand } = makeFakeSocket();
    const socket = { sendWeaponSelection, sendFireCommand } as unknown as {
      sendWeaponSelection(weaponId: 'railgun' | 'nailgun'): void;
      sendFireCommand(
        sequence: number,
        weaponId: 'railgun' | 'nailgun',
        aimDirection: { x: number; y: number; z: number },
        viewTick: number,
      ): void;
    };
    const network = createCombatNetwork();
    network.bind(socket as unknown as GameSocket);

    network.sendWeaponSelection('railgun');
    expect(sendWeaponSelection).toHaveBeenCalledWith('railgun');

    network.sendFireCommand('railgun', { x: 0, y: 0, z: -1 }, 5);
    expect(sendFireCommand).toHaveBeenCalledWith(
      1,
      'railgun',
      { x: 0, y: 0, z: -1 },
      5,
    );

    network.sendFireCommand('nailgun', { x: 1, y: 0, z: 0 }, 6);
    expect(sendFireCommand).toHaveBeenCalledWith(
      2,
      'nailgun',
      { x: 1, y: 0, z: 0 },
      6,
    );

    network.destroy();
  });

  it('dispatches combat events to registered handlers', async () => {
    const { createCombatNetwork } = await import('./combat');
    const { sendWeaponSelection, sendFireCommand } = makeFakeSocket();
    const socket = { sendWeaponSelection, sendFireCommand } as unknown as {
      sendWeaponSelection(weaponId: 'railgun' | 'nailgun'): void;
      sendFireCommand(
        sequence: number,
        weaponId: 'railgun' | 'nailgun',
        aimDirection: { x: number; y: number; z: number },
        viewTick: number,
      ): void;
    };
    const network = createCombatNetwork();
    network.bind(socket as unknown as GameSocket);

    const onShotResult = vi.fn();
    const onDamageEvent = vi.fn();
    const onDeathEvent = vi.fn();
    const onRespawnEvent = vi.fn();
    const onPickupEvent = vi.fn();

    network.onShotResult(onShotResult);
    network.onDamageEvent(onDamageEvent);
    network.onDeathEvent(onDeathEvent);
    network.onRespawnEvent(onRespawnEvent);
    network.onPickupEvent(onPickupEvent);

    const shotResult: ShotResult = {
      type: 'shotResult',
      sequence: 1,
      hit: true,
      targetId: 2,
      serverTick: 10,
    };
    const damageEvent: DamageEvent = {
      type: 'damageEvent',
      eventId: 1,
      attackerId: 2,
      targetId: 1,
      damage: 100,
      remainingHealth: 0,
      knockback: { x: 0, y: 0, z: 0 },
      serverTick: 11,
    };
    const deathEvent: DeathEvent = {
      type: 'deathEvent',
      playerId: 1,
      serverTick: 12,
    };
    const respawnEvent: RespawnEvent = {
      type: 'respawnEvent',
      playerId: 1,
      serverTick: 13,
    };
    const pickupEvent: PickupEvent = {
      type: 'pickupEvent',
      pickupId: 1,
      collectedBy: 1,
      serverTick: 14,
    };

    network.socketCallbacks.onShotResult(shotResult);
    network.socketCallbacks.onDamageEvent(damageEvent);
    network.socketCallbacks.onDeathEvent(deathEvent);
    network.socketCallbacks.onRespawnEvent(respawnEvent);
    network.socketCallbacks.onPickupEvent(pickupEvent);

    expect(onShotResult).toHaveBeenCalledWith(shotResult);
    expect(onDamageEvent).toHaveBeenCalledWith(damageEvent);
    expect(onDeathEvent).toHaveBeenCalledWith(deathEvent);
    expect(onRespawnEvent).toHaveBeenCalledWith(respawnEvent);
    expect(onPickupEvent).toHaveBeenCalledWith(pickupEvent);

    network.destroy();
  });
});
