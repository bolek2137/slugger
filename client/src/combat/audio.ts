/** Combat audio for SLUGGER.
 *
 * Web Audio synthesis with filtered noise, layered harmonics and gentle
 * compression. All sounds are cosmetic; the server decides outcomes.
 * The AudioContext is created lazily after a user gesture.
 */

type OscillatorType = OscillatorNode['type'];
type FilterType = BiquadFilterNode['type'];

interface ToneOptions {
  attack?: number;
  endFrequency?: number;
  filterType?: FilterType;
  filterFrequency?: number;
}

let audioContext: AudioContext | null = null;
let masterGain: GainNode | null = null;

function ensureAudioContext(): AudioContext {
  if (!audioContext) {
    const Ctor =
      typeof window !== 'undefined'
        ? window.AudioContext ||
          (window as unknown as { webkitAudioContext?: typeof AudioContext })
            .webkitAudioContext
        : undefined;
    if (!Ctor) {
      throw new Error('Web Audio API is not available in this browser');
    }
    audioContext = new Ctor();
  }
  if (audioContext.state === 'suspended') {
    void audioContext.resume();
  }
  return audioContext;
}

function outputNode(context: AudioContext): GainNode {
  if (!masterGain) {
    masterGain = context.createGain();
    masterGain.gain.value = 0.85;
    if (typeof context.createDynamicsCompressor === 'function') {
      const compressor = context.createDynamicsCompressor();
      compressor.threshold.value = -20;
      compressor.knee.value = 18;
      compressor.ratio.value = 4;
      compressor.attack.value = 0.003;
      compressor.release.value = 0.2;
      masterGain.connect(compressor);
      compressor.connect(context.destination);
    } else {
      masterGain.connect(context.destination);
    }
  }
  return masterGain;
}

function createGainNode(context: AudioContext): GainNode {
  const gain = context.createGain();
  gain.connect(outputNode(context));
  return gain;
}

function connectSource(
  context: AudioContext,
  source: AudioNode,
  gain: GainNode,
  options: ToneOptions,
): void {
  if (options.filterType && typeof context.createBiquadFilter === 'function') {
    const filter = context.createBiquadFilter();
    filter.type = options.filterType;
    filter.frequency.setValueAtTime(
      options.filterFrequency ?? 1200,
      context.currentTime,
    );
    filter.Q.value = 0.7;
    source.connect(filter);
    filter.connect(gain);
    return;
  }
  source.connect(gain);
}

function envelope(
  gain: GainNode,
  now: number,
  peak: number,
  attack: number,
  duration: number,
): void {
  const safeAttack = Math.min(Math.max(attack, 0.001), duration / 3);
  gain.gain.setValueAtTime(0.0001, now);
  gain.gain.exponentialRampToValueAtTime(
    Math.max(peak, 0.0002),
    now + safeAttack,
  );
  gain.gain.exponentialRampToValueAtTime(0.0001, now + duration);
}

function playTone(
  context: AudioContext,
  frequency: number,
  type: OscillatorType,
  duration: number,
  volume: number,
  startTime?: number,
  options: ToneOptions = {},
): void {
  const now = startTime ?? context.currentTime;
  const oscillator = context.createOscillator();
  const gain = createGainNode(context);
  oscillator.type = type;
  oscillator.frequency.setValueAtTime(frequency, now);
  if (options.endFrequency !== undefined) {
    oscillator.frequency.exponentialRampToValueAtTime(
      Math.max(options.endFrequency, 0.001),
      now + duration,
    );
  }
  envelope(gain, now, volume, options.attack ?? 0.003, duration);
  connectSource(context, oscillator, gain, options);
  oscillator.start(now);
  oscillator.stop(now + duration);
}

function playNoise(
  context: AudioContext,
  duration: number,
  volume: number,
  startTime?: number,
  filterType?: FilterType,
  filterFrequency?: number,
): void {
  const now = startTime ?? context.currentTime;
  const size = Math.max(1, Math.floor(context.sampleRate * duration));
  const buffer = context.createBuffer(1, size, context.sampleRate);
  const data = buffer.getChannelData(0);
  for (let i = 0; i < size; i += 1) {
    data[i] = Math.random() * 2 - 1;
  }
  const noise = context.createBufferSource();
  noise.buffer = buffer;
  const gain = createGainNode(context);
  envelope(gain, now, volume, 0.002, duration);
  connectSource(context, noise, gain, { filterType, filterFrequency });
  noise.start(now);
  noise.stop(now + duration);
}

function playSweep(
  context: AudioContext,
  from: number,
  to: number,
  duration: number,
  type: OscillatorType,
  volume: number,
  startTime?: number,
  options: ToneOptions = {},
): void {
  playTone(context, from, type, duration, volume, startTime, {
    ...options,
    endFrequency: to,
  });
}

export interface CombatAudio {
  unlock(): void;
  playRailgunFire(): void;
  playRailgunHit(isKill: boolean): void;
  playNailgunFire(): void;
  playNailgunHit(): void;
  playDamageTaken(): void;
  playDeath(): void;
  playRespawn(): void;
  playPickup(): void;
  playHeadshotSound(): void;
  destroy(): void;
}

export function createCombatAudio(): CombatAudio {
  let destroyed = false;
  const context = (): AudioContext => {
    if (destroyed) throw new Error('combat audio has been destroyed');
    return ensureAudioContext();
  };

  return {
    unlock(): void {
      if (!destroyed) context();
    },

    playRailgunFire(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      playNoise(c, 0.06, 0.18, now, 'highpass', 1700);
      playSweep(c, 1500, 110, 0.18, 'sawtooth', 0.17, now, {
        attack: 0.004,
        filterType: 'lowpass',
        filterFrequency: 3200,
      });
      playTone(c, 95, 'sine', 0.26, 0.28, now, {
        attack: 0.003,
        endFrequency: 45,
      });
      playTone(c, 2600, 'triangle', 0.05, 0.07, now, { attack: 0.002 });
    },

    playRailgunHit(isKill: boolean): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      if (isKill) {
        playNoise(c, 0.16, 0.22, now, 'lowpass', 900);
        playTone(c, 95, 'sine', 0.36, 0.28, now, {
          attack: 0.003,
          endFrequency: 38,
        });
        playTone(c, 220, 'triangle', 0.2, 0.1, now, {
          attack: 0.004,
          endFrequency: 110,
        });
      } else {
        playNoise(c, 0.07, 0.11, now, 'bandpass', 1200);
        playTone(c, 180, 'triangle', 0.14, 0.15, now, {
          attack: 0.003,
          endFrequency: 85,
        });
        playTone(c, 650, 'sine', 0.1, 0.05, now, { attack: 0.002 });
      }
    },

    playNailgunFire(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      const pitch = 1050 + Math.random() * 120;
      playTone(c, pitch, 'square', 0.045, 0.08, now, {
        attack: 0.002,
        endFrequency: pitch * 0.55,
        filterType: 'lowpass',
        filterFrequency: 2400,
      });
      playNoise(c, 0.025, 0.045, now, 'highpass', 2600);
    },

    playNailgunHit(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      playTone(c, 1150, 'sine', 0.08, 0.09, now, {
        attack: 0.002,
        endFrequency: 720,
      });
      playNoise(c, 0.035, 0.045, now, 'highpass', 3000);
    },

    playDamageTaken(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      playTone(c, 160, 'sine', 0.26, 0.2, now, {
        attack: 0.004,
        endFrequency: 65,
      });
      playNoise(c, 0.08, 0.08, now, 'lowpass', 500);
    },

    playDeath(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      playSweep(c, 220, 55, 0.8, 'sawtooth', 0.2, now, {
        attack: 0.01,
        filterType: 'lowpass',
        filterFrequency: 850,
      });
      playTone(c, 110, 'sine', 0.9, 0.18, now, {
        attack: 0.01,
        endFrequency: 35,
      });
      playNoise(c, 0.35, 0.14, now, 'lowpass', 400);
    },

    playRespawn(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      // C5–E5–G5–C6: a gentle, optimistic return.
      [523.25, 659.25, 783.99, 1046.5].forEach((frequency, index) => {
        playTone(c, frequency, 'sine', 0.22, 0.13, now + index * 0.09, {
          attack: 0.008,
        });
      });
      playTone(c, 1568, 'triangle', 0.3, 0.045, now + 0.27, {
        attack: 0.01,
      });
    },

    playPickup(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      playTone(c, 880, 'sine', 0.16, 0.13, now, {
        attack: 0.004,
        endFrequency: 1320,
      });
      playTone(c, 1760, 'sine', 0.2, 0.05, now + 0.04, { attack: 0.006 });
    },

    playHeadshotSound(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      // Low impact plus a bright C-major arpeggio: a crisp, rewarding cue.
      playNoise(c, 0.05, 0.14, now, 'highpass', 2600);
      playTone(c, 220, 'sine', 0.22, 0.28, now, {
        attack: 0.003,
        endFrequency: 55,
      });
      const chime = [1046.5, 1318.5, 1568, 2093];
      chime.forEach((frequency, index) => {
        playTone(c, frequency, 'sine', 0.34, 0.12, now + index * 0.035, {
          attack: 0.004,
        });
      });
      playTone(c, 2637, 'triangle', 0.28, 0.05, now + 0.12, {
        attack: 0.01,
      });
    },

    destroy(): void {
      destroyed = true;
      if (audioContext && audioContext.state !== 'closed') {
        void audioContext.close();
      }
      audioContext = null;
      masterGain = null;
    },
  };
}
