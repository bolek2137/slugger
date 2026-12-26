import { describe, expect, it } from 'vitest';
import {
  decodeServerCombatEvent,
  encodeFireCommand,
  encodeWeaponSelection,
  isServerCombatEvent,
} from './combat';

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
