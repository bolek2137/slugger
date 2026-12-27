import { afterEach, describe, expect, it, vi } from 'vitest';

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
});

interface AudioContextLike {
  close: ReturnType<typeof vi.fn>;
  state: string;
}
