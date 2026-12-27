import { afterEach, describe, it, vi } from 'vitest';
import type { DamageEvent, ShotResult } from '../game/contract';

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

function stubDomAndAudio(): void {
  const created: HTMLElement[] = [];
  const fakeStyle: Record<string, string> = {};
  const makeEl = (): HTMLElement => {
    const el: HTMLElement = {
      style: fakeStyle as unknown as CSSStyleDeclaration,
      textContent: '',
      appendChild: vi.fn(() => el) as unknown as () => never,
      remove: vi.fn(),
      setAttribute: vi.fn(),
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    } as unknown as HTMLElement;
    created.push(el);
    return el;
  };
  const document = {
    createElement: vi.fn(() => makeEl()),
    body: {
      appendChild: vi.fn((child: unknown) => child),
    } as unknown as HTMLElement,
  } as unknown as Document;
  vi.stubGlobal('document', document);

  const gain = {
    gain: {
      setValueAtTime: vi.fn(),
      exponentialRampToValueAtTime: vi.fn(),
    },
    connect: vi.fn(),
  };
  const oscillator = {
    type: 'sine',
    frequency: {
      setValueAtTime: vi.fn(),
      exponentialRampToValueAtTime: vi.fn(),
    },
    connect: vi.fn(),
    start: vi.fn(),
    stop: vi.fn(),
  };
  const bufferSource = {
    buffer: null as unknown,
    connect: vi.fn(),
    start: vi.fn(),
    stop: vi.fn(),
  };
  const context = {
    createOscillator: vi.fn(() => oscillator),
    createGain: vi.fn(() => gain),
    createBuffer: vi.fn(() => ({
      getChannelData: vi.fn(() => new Float32Array(0)),
    })),
    createBufferSource: vi.fn(() => bufferSource),
    sampleRate: 44100,
    destination: {},
    currentTime: 0,
    state: 'running',
    resume: vi.fn(() => Promise.resolve()),
    close: vi.fn(() => Promise.resolve()),
  };
  // A regular function (arrow functions cannot be used with `new`).
  function MockAudioContext() {
    return context;
  }
  vi.stubGlobal('window', {
    AudioContext: MockAudioContext,
    webkitAudioContext: undefined,
  });
}

describe('combat HUD', () => {
  it('composes health, weapon and crosshair and routes combat events', async () => {
    stubDomAndAudio();
    const { createCombatHUD } = await import('./hud');
    const hud = createCombatHUD();

    // Health from snapshot (above 100 supported).
    hud.setHealth(125);

    // Railgun kill damage.
    const killEvent: DamageEvent = {
      type: 'damageEvent',
      eventId: 1,
      attackerId: 2,
      targetId: 1,
      damage: 100,
      remainingHealth: 0,
      knockback: { x: 0, y: 0, z: 0 },
      serverTick: 10,
      hitLocation: 'head',
    };
    hud.onDamageEvent(killEvent);

    // Nailgun wound damage.
    const woundEvent: DamageEvent = {
      type: 'damageEvent',
      eventId: 2,
      attackerId: 2,
      targetId: 1,
      damage: 5,
      remainingHealth: 20,
      knockback: { x: 0, y: 0, z: 0 },
      serverTick: 11,
      hitLocation: 'body',
    };
    hud.onDamageEvent(woundEvent);

    // Shot result: confirmed hit.
    const shotHit: ShotResult = {
      type: 'shotResult',
      sequence: 1,
      shooterId: 1,
      weaponId: 'railgun',
      origin: { x: 0, y: 1, z: 0 },
      end: { x: 5, y: 1, z: 0 },
      hit: true,
      targetId: 2,
      serverTick: 12,
    };
    hud.onShotResult(shotHit);

    // Shot result: miss.
    const shotMiss: ShotResult = {
      type: 'shotResult',
      sequence: 2,
      shooterId: 1,
      weaponId: 'railgun',
      origin: { x: 0, y: 1, z: 0 },
      end: { x: 50, y: 1, z: 0 },
      hit: false,
      targetId: null,
      serverTick: 13,
    };
    hud.onShotResult(shotMiss);

    hud.onDeathEvent({ type: 'deathEvent', playerId: 1, serverTick: 14 });
    hud.onRespawnEvent({ type: 'respawnEvent', playerId: 1, serverTick: 15 });
    hud.onPickupEvent({
      type: 'pickupEvent',
      pickupId: 1,
      collectedBy: 1,
      serverTick: 16,
    });

    hud.setWeapon('railgun');
    hud.setWeapon('nailgun');

    hud.destroy();
  });
});
