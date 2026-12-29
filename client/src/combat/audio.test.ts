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
  const filter = {
    type: 'lowpass',
    frequency: {
      setValueAtTime: vi.fn(),
      exponentialRampToValueAtTime: vi.fn(),
    },
    Q: { value: 0 },
    connect: vi.fn(),
  };
  const compressor = {
    threshold: { value: 0 },
    knee: { value: 0 },
    ratio: { value: 0 },
    attack: { value: 0 },
    release: { value: 0 },
    connect: vi.fn(),
  };
  const makeOscillator = () => ({
    type: 'sine',
    frequency: {
      setValueAtTime: vi.fn(),
      exponentialRampToValueAtTime: vi.fn(),
    },
    connect: vi.fn(),
    start: vi.fn(),
    stop: vi.fn(),
  });
  const bufferSource = {
    buffer: null as unknown,
    connect: vi.fn(),
    start: vi.fn(),
    stop: vi.fn(),
  };
  const context = {
    createOscillator: vi.fn(() => makeOscillator()),
    createGain: vi.fn(() => gain),
    createBiquadFilter: vi.fn(() => filter),
    createDynamicsCompressor: vi.fn(() => compressor),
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

  it('synthesises a layered headshot impact and reward chime', async () => {
    const { context } = mockAudioContext();
    const { createCombatAudio } = await import('./audio');
    const audio = createCombatAudio();

    audio.playHeadshotSound();

    expect(context.createOscillator).toHaveBeenCalled();
    expect(context.createBufferSource).toHaveBeenCalled();
    expect(context.createBiquadFilter).toHaveBeenCalled();
    const frequencies = context.createOscillator.mock.results.map(
      (result) =>
        result.value.frequency.setValueAtTime.mock.calls[0][0] as number,
    );
    expect(frequencies).toContain(1046.5);
    expect(frequencies).toContain(1318.5);
    expect(frequencies).toContain(1568);
    expect(frequencies).toContain(2093);
  });

  it('keeps headshot levels moderate and includes a low impact sweep', async () => {
    const { context } = mockAudioContext();
    const { createCombatAudio } = await import('./audio');
    const audio = createCombatAudio();

    audio.playHeadshotSound();

    const firstOscillator = context.createOscillator.mock.results[0].value;
    expect(firstOscillator.frequency.setValueAtTime).toHaveBeenCalledWith(
      220,
      expect.any(Number),
    );
    expect(
      firstOscillator.frequency.exponentialRampToValueAtTime,
    ).toHaveBeenCalledWith(55, expect.any(Number));

    const peaks = context.createGain.mock.results.flatMap((result) =>
      result.value.gain.exponentialRampToValueAtTime.mock.calls.map(
        (call: unknown[]) => call[0] as number,
      ),
    );
    expect(Math.max(...peaks)).toBeLessThanOrEqual(0.28);
    expect(peaks.some((peak) => peak > 0.05)).toBe(true);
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

    expect(context.createOscillator).toHaveBeenCalledTimes(30);
    expect(context.createBufferSource).toHaveBeenCalledTimes(5);
  });
});

interface AudioContextLike {
  close: ReturnType<typeof vi.fn>;
  state: string;
  resume: ReturnType<typeof vi.fn>;
  createOscillator: ReturnType<typeof vi.fn>;
  createGain: ReturnType<typeof vi.fn>;
  createBiquadFilter: ReturnType<typeof vi.fn>;
  createDynamicsCompressor: ReturnType<typeof vi.fn>;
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

function frequencyRamps(context: AudioContextLike): unknown[][] {
  return context.createOscillator.mock.results.flatMap(
    (result) => result.value.frequency.exponentialRampToValueAtTime.mock.calls,
  );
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

    // The headshot reward cue includes a low 220 Hz -> 55 Hz impact sweep.
    expect(frequencyRamps(context).some((call) => call[0] === 55)).toBe(true);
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

    // Body hits play impact sounds but never the headshot reward chime.
    expect(frequencyRamps(context).some((call) => call[0] === 55)).toBe(false);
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

    expect(frequencyRamps(context).some((call) => call[0] === 55)).toBe(false);
    hud.destroy();
  });
});
