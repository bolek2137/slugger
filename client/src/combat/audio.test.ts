import { afterEach, describe, expect, it, vi } from 'vitest';
import type { DamageEvent } from '../game/contract';

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

function mockAudioContext(): { context: AudioContextLike } {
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
  return { context };
}

describe('combat audio', () => {
  it('creates and plays all sound types without throwing', async () => {
    mockAudioContext();
    const { createCombatAudio } = await import('./audio');
    const audio = createCombatAudio();

    audio.unlock();
    audio.playRailgunFire();
    audio.playRailgunHit(true);
    audio.playRailgunHit(false);
    audio.playNailgunFire();
    audio.playNailgunHit();
    audio.playDamageTaken();
    audio.playDeath();
    audio.playRespawn();
    audio.playPickup();

    audio.destroy();
  });

  it('destroys the audio context', async () => {
    const { context } = mockAudioContext();
    const { createCombatAudio } = await import('./audio');
    const audio = createCombatAudio();

    // Initialise the context by playing a sound.
    audio.playPickup();
    audio.destroy();

    expect(context.close).toHaveBeenCalled();
  });

  it('synthesises a bone-crunch sound using oscillators and noise (no external assets)', async () => {
    const { context } = mockAudioContext();
    const { createCombatAudio } = await import('./audio');
    const audio = createCombatAudio();

    audio.playHeadshotSound();

    // Bone-crunch layers an oscillator sweep with a noise burst.
    expect(context.createOscillator).toHaveBeenCalled();
    expect(context.createBufferSource).toHaveBeenCalled();
  });

  it('uses reasonable pitch and volume for the headshot sound', async () => {
    const { context } = mockAudioContext();
    const { createCombatAudio } = await import('./audio');
    const audio = createCombatAudio();

    audio.playHeadshotSound();

    // Low downward sweep: 220 Hz -> 55 Hz (bone-crunchy, not painful).
    const oscillator = context.createOscillator.mock.results[0].value;
    expect(oscillator.frequency.setValueAtTime).toHaveBeenCalledWith(
      220,
      expect.any(Number),
    );
    expect(
      oscillator.frequency.exponentialRampToValueAtTime,
    ).toHaveBeenCalledWith(55, expect.any(Number));
    // Moderate volume (0.18 for the sweep, 0.12 for the noise burst).
    const gain = context.createGain.mock.results[0].value;
    expect(gain.gain.setValueAtTime).toHaveBeenCalledWith(
      0.18,
      expect.any(Number),
    );
  });

  it('does not play the headshot sound when the audio is destroyed', async () => {
    const { context } = mockAudioContext();
    const { createCombatAudio } = await import('./audio');
    const audio = createCombatAudio();

    audio.destroy();
    audio.playHeadshotSound();

    expect(context.createOscillator).not.toHaveBeenCalled();
    expect(context.createBufferSource).not.toHaveBeenCalled();
  });

  it('resumes a suspended audio context when unlocked from a user gesture', async () => {
    const { context } = mockAudioContext();
    context.state = 'suspended';
    const { createCombatAudio } = await import('./audio');
    const audio = createCombatAudio();

    audio.unlock();

    expect(context.resume).toHaveBeenCalled();
    audio.destroy();
  });

  it('resumes a suspended audio context before playing the headshot sound', async () => {
    const { context } = mockAudioContext();
    context.state = 'suspended';
    const { createCombatAudio } = await import('./audio');
    const audio = createCombatAudio();

    audio.playHeadshotSound();

    expect(context.resume).toHaveBeenCalled();
  });

  it('allows multiple rapid headshots without throwing', async () => {
    const { context } = mockAudioContext();
    const { createCombatAudio } = await import('./audio');
    const audio = createCombatAudio();

    for (let i = 0; i < 5; i += 1) {
      audio.playHeadshotSound();
    }

    expect(context.createOscillator).toHaveBeenCalledTimes(5);
    expect(context.createBufferSource).toHaveBeenCalledTimes(5);
  });
});

interface AudioContextLike {
  close: ReturnType<typeof vi.fn>;
  state: string;
  resume: ReturnType<typeof vi.fn>;
  createOscillator: ReturnType<typeof vi.fn>;
  createGain: ReturnType<typeof vi.fn>;
  createBufferSource: ReturnType<typeof vi.fn>;
}

/** Minimal DOM stubs so `createCombatHUD` can be exercised under vitest's node env. */
function stubDom(): void {
  vi.stubGlobal('document', {
    createElement: vi.fn(() => ({
      style: {},
      appendChild: vi.fn(),
      remove: vi.fn(),
      classList: { add: vi.fn(), remove: vi.fn(), contains: vi.fn() },
      textContent: '',
      innerHTML: '',
      hidden: false,
    })),
  });
}

describe('headshot audio integration (DamageEvent -> playback)', () => {
  const makeHeadshotEvent = (
    overrides: Partial<DamageEvent> = {},
  ): DamageEvent => ({
    type: 'damageEvent',
    eventId: 1,
    attackerId: 1,
    targetId: 2,
    damage: 30, // nailgun headshot damage; below railgun kill threshold (100)
    remainingHealth: 70,
    knockback: { x: 0, y: 0, z: 0 },
    serverTick: 5,
    hitLocation: 'head',
    ...overrides,
  });

  const makeBodyEvent = (
    overrides: Partial<DamageEvent> = {},
  ): DamageEvent => ({
    ...makeHeadshotEvent(),
    damage: 5,
    remainingHealth: 95,
    hitLocation: 'body',
    ...overrides,
  });

  it('plays the headshot sound on a server-confirmed headshot hit', async () => {
    const { context } = mockAudioContext();
    stubDom();
    const { createCombatHUD } = await import('./hud');

    const hud = createCombatHUD({
      appendChild: vi.fn(),
    } as unknown as HTMLElement);
    hud.onDamageEvent(makeHeadshotEvent());

    // playHeadshotSound uses a low 220 Hz -> 55 Hz exponential sweep; no other
    // damage-event sound ramps frequency, so this uniquely identifies the
    // bone-crunch synthesis being triggered by a headshot.
    expect(
      context.createOscillator.mock.results[0].value.frequency
        .exponentialRampToValueAtTime,
    ).toHaveBeenCalledWith(55, expect.any(Number));
    hud.destroy();
  });

  it('does not play the headshot sound on a body hit', async () => {
    const { context } = mockAudioContext();
    stubDom();
    const { createCombatHUD } = await import('./hud');

    const hud = createCombatHUD({
      appendChild: vi.fn(),
    } as unknown as HTMLElement);
    hud.onDamageEvent(makeBodyEvent());

    // Body hits play impact/damage sounds but never the headshot sweep.
    expect(
      context.createOscillator.mock.results[0].value.frequency
        .exponentialRampToValueAtTime,
    ).not.toHaveBeenCalled();
    hud.destroy();
  });

  it('does not play the headshot sound for a client-predicted headshot the server says was a body hit', async () => {
    const { context } = mockAudioContext();
    stubDom();
    const { createCombatHUD } = await import('./hud');

    const hud = createCombatHUD({
      appendChild: vi.fn(),
    } as unknown as HTMLElement);
    // The server is authoritative: even if the client expected a headshot, the
    // DamageEvent carries hitLocation = 'body', so no bone-crunch plays.
    hud.onDamageEvent(makeBodyEvent({ damage: 30 }));

    expect(
      context.createOscillator.mock.results[0].value.frequency
        .exponentialRampToValueAtTime,
    ).not.toHaveBeenCalled();
    hud.destroy();
  });
});
