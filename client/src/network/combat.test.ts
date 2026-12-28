import { describe, expect, it, vi } from 'vitest';
import {
  decodeServerCombatEvent,
  encodeFireCommand,
  encodeWeaponSelection,
  isServerCombatEvent,
} from './combat';
import type {
  DamageEvent,
  DeathEvent,
  PickupEvent,
  ProjectileSpawnEvent,
  RespawnEvent,
  ShotResult,
} from '../game/contract';
import type { GameSocket } from './socket';

describe('combat message encoding', () => {
  it('encodes a weapon selection intention', () => {
    expect(encodeWeaponSelection('nailgun')).toBe(
      '{"type":"weaponSelect","weaponId":"nailgun"}',
    );
    expect(encodeWeaponSelection('railgun')).toBe(
      '{"type":"weaponSelect","weaponId":"railgun"}',
    );
  });

  it('encodes a fire command intention', () => {
    expect(encodeFireCommand(7, 'railgun', { x: 0, y: 0, z: -1 }, 120)).toBe(
      '{"type":"fireCommand","sequence":7,"weaponId":"railgun","aimDirection":{"x":0,"y":0,"z":-1},"viewTick":120}',
    );
  });
});

describe('combat event decoding', () => {
  it('recognizes server combat events by type', () => {
    expect(
      isServerCombatEvent({
        type: 'shotResult',
        sequence: 1,
        hit: true,
        targetId: null,
        serverTick: 5,
      }),
    ).toBe(true);
    expect(
      isServerCombatEvent({
        type: 'damageEvent',
        eventId: 1,
        attackerId: 1,
        targetId: 2,
        damage: 100,
        remainingHealth: 0,
        knockback: { x: 0, y: 0, z: 0 },
        serverTick: 5,
      }),
    ).toBe(true);
    expect(
      isServerCombatEvent({ type: 'deathEvent', playerId: 2, serverTick: 5 }),
    ).toBe(true);
    expect(
      isServerCombatEvent({ type: 'respawnEvent', playerId: 2, serverTick: 6 }),
    ).toBe(true);
    expect(
      isServerCombatEvent({
        type: 'pickupEvent',
        pickupId: 3,
        collectedBy: 1,
        serverTick: 5,
      }),
    ).toBe(true);
    expect(
      isServerCombatEvent({
        type: 'projectileSpawn',
        projectileId: 1,
        ownerId: 1,
        position: { x: 0, y: 1, z: 0 },
        velocity: { x: 0, y: 0, z: -30 },
        weaponId: 'nailgun',
        serverTick: 5,
      }),
    ).toBe(true);
    expect(
      isServerCombatEvent({
        type: 'snapshot',
        serverTick: 5,
        snapshotSequence: 1,
        players: [],
      }),
    ).toBe(false);
    expect(isServerCombatEvent('not an object')).toBe(false);
    expect(isServerCombatEvent(null)).toBe(false);
  });

  it('decodes a combat event or returns null', () => {
    const event = {
      type: 'shotResult',
      sequence: 2,
      hit: false,
      targetId: null,
      serverTick: 10,
    };
    expect(decodeServerCombatEvent(event)).toEqual(event);
    expect(
      decodeServerCombatEvent({
        type: 'hello',
        productVersion: '0.1.0',
        protocolVersion: 2,
      }),
    ).toBeNull();
  });
});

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
    const sendWeaponSelection = vi.fn();
    const sendFireCommand = vi.fn();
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
      'railgun',
      { x: 0, y: 0, z: -1 },
      5,
    );

    network.sendFireCommand('nailgun', { x: 1, y: 0, z: 0 }, 6);
    expect(sendFireCommand).toHaveBeenCalledWith(
      'nailgun',
      { x: 1, y: 0, z: 0 },
      6,
    );

    network.destroy();
  });

  it('dispatches combat events to registered handlers', async () => {
    const { createCombatNetwork } = await import('./combat');
    const sendWeaponSelection = vi.fn();
    const sendFireCommand = vi.fn();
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
    const onProjectileSpawn = vi.fn();

    network.onShotResult(onShotResult);
    network.onDamageEvent(onDamageEvent);
    network.onDeathEvent(onDeathEvent);
    network.onRespawnEvent(onRespawnEvent);
    network.onPickupEvent(onPickupEvent);
    network.onProjectileSpawn(onProjectileSpawn);

    const shotResult: ShotResult = {
      type: 'shotResult',
      sequence: 1,
      shooterId: 1,
      weaponId: 'railgun',
      origin: { x: 0, y: 1, z: 0 },
      end: { x: 5, y: 1, z: 0 },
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
      hitLocation: 'body',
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
    const projectileSpawn: ProjectileSpawnEvent = {
      type: 'projectileSpawn',
      projectileId: 1,
      ownerId: 1,
      position: { x: 0, y: 1, z: 0 },
      velocity: { x: 0, y: 0, z: -30 },
      weaponId: 'nailgun',
      serverTick: 15,
    };

    network.socketCallbacks.onShotResult(shotResult);
    network.socketCallbacks.onDamageEvent(damageEvent);
    network.socketCallbacks.onDeathEvent(deathEvent);
    network.socketCallbacks.onRespawnEvent(respawnEvent);
    network.socketCallbacks.onPickupEvent(pickupEvent);
    network.socketCallbacks.onProjectileSpawn(projectileSpawn);

    expect(onShotResult).toHaveBeenCalledWith(shotResult);
    expect(onDamageEvent).toHaveBeenCalledWith(damageEvent);
    expect(onDeathEvent).toHaveBeenCalledWith(deathEvent);
    expect(onRespawnEvent).toHaveBeenCalledWith(respawnEvent);
    expect(onPickupEvent).toHaveBeenCalledWith(pickupEvent);
    expect(onProjectileSpawn).toHaveBeenCalledWith(projectileSpawn);

    network.destroy();
  });
});
