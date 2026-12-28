/** Combat audio for SLUGGER Phase 2.
 *
 * Web Audio API sound feedback synthesised from oscillators and noise — no
 * external audio assets. All sounds are cosmetic; the server decides
 * authoritative outcomes.
 *
 * The AudioContext is created lazily and resumed on first use, since
 * browsers require a user gesture before audio can play.
 */

type OscillatorType = OscillatorNode['type'];

let audioContext: AudioContext | null = null;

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

function createGainNode(context: AudioContext): GainNode {
  const gain = context.createGain();
  gain.connect(context.destination);
  return gain;
}

function playTone(
  context: AudioContext,
  frequency: number,
  type: OscillatorType,
  durationSeconds: number,
  volume: number,
  startTime?: number,
): void {
  const now = startTime ?? context.currentTime;
  const oscillator = context.createOscillator();
  const gain = createGainNode(context);

  oscillator.type = type;
  oscillator.frequency.setValueAtTime(frequency, now);
  gain.gain.setValueAtTime(volume, now);
  gain.gain.exponentialRampToValueAtTime(0.001, now + durationSeconds);

  oscillator.connect(gain);
  oscillator.start(now);
  oscillator.stop(now + durationSeconds);
}

function playNoiseBurst(
  context: AudioContext,
  durationSeconds: number,
  volume: number,
  startTime?: number,
): void {
  const now = startTime ?? context.currentTime;
  const bufferSize = context.sampleRate * durationSeconds;
  const buffer = context.createBuffer(1, bufferSize, context.sampleRate);
  const data = buffer.getChannelData(0);
  for (let i = 0; i < bufferSize; i += 1) {
    data[i] = Math.random() * 2 - 1;
  }

  const noise = context.createBufferSource();
  noise.buffer = buffer;
  const gain = createGainNode(context);
  gain.gain.setValueAtTime(volume, now);
  gain.gain.exponentialRampToValueAtTime(0.001, now + durationSeconds);
  noise.connect(gain);
  noise.start(now);
  noise.stop(now + durationSeconds);
}

function playSweep(
  context: AudioContext,
  fromFrequency: number,
  toFrequency: number,
  durationSeconds: number,
  type: OscillatorType,
  volume: number,
  startTime?: number,
): void {
  const now = startTime ?? context.currentTime;
  const oscillator = context.createOscillator();
  const gain = createGainNode(context);

  oscillator.type = type;
  oscillator.frequency.setValueAtTime(fromFrequency, now);
  oscillator.frequency.exponentialRampToValueAtTime(
    toFrequency,
    now + durationSeconds,
  );
  gain.gain.setValueAtTime(volume, now);
  gain.gain.exponentialRampToValueAtTime(0.001, now + durationSeconds);

  oscillator.connect(gain);
  oscillator.start(now);
  oscillator.stop(now + durationSeconds);
}

export interface CombatAudio {
  /** Unlock/resume the browser AudioContext from a user gesture. */
  unlock(): void;
  /** Railgun discharge (charge release + sharp zap). */
  playRailgunFire(): void;
  /** Railgun impact: `isKill` for 100 damage kill feedback. */
  playRailgunHit(isKill: boolean): void;
  /** Nailgun shot (quick mechanical click). */
  playNailgunFire(): void;
  /** Nailgun impact on target. */
  playNailgunHit(): void;
  /** Local player took damage. */
  playDamageTaken(): void;
  /** Local player died. */
  playDeath(): void;
  /** Local player respawned. */
  playRespawn(): void;
  /** Health pickup collected. */
  playPickup(): void;
  /** Server-confirmed headshot: bone-crunch feedback (cosmetic only). */
  playHeadshotSound(): void;
  /** Release the AudioContext. */
  destroy(): void;
}

/** Creates synthesised combat audio feedback. */
export function createCombatAudio(): CombatAudio {
  let destroyed = false;

  const context = (): AudioContext => {
    if (destroyed) {
      throw new Error('combat audio has been destroyed');
    }
    return ensureAudioContext();
  };

  return {
    unlock(): void {
      if (destroyed) return;
      context();
    },

    playRailgunFire(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      // Charge-up sweep, then a sharp high-frequency zap.
      playSweep(c, 220, 880, 0.12, 'sawtooth', 0.15, now);
      playTone(c, 3000, 'square', 0.08, 0.2, now + 0.12);
      playNoiseBurst(c, 0.06, 0.18, now + 0.12);
    },

    playRailgunHit(isKill: boolean): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      // Low impact thud plus noise burst.
      playTone(c, isKill ? 60 : 110, 'sine', 0.25, 0.25, now);
      playNoiseBurst(c, 0.15, isKill ? 0.3 : 0.15, now);
      if (isKill) {
        // Kill: descending minor-third double hit.
        playTone(c, 120, 'sine', 0.3, 0.2, now + 0.1);
        playTone(c, 90, 'sine', 0.4, 0.15, now + 0.2);
      }
    },

    playNailgunFire(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      playTone(c, 1200, 'square', 0.05, 0.12, now);
    },

    playNailgunHit(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      playTone(c, 900, 'sine', 0.12, 0.18, now);
      playNoiseBurst(c, 0.05, 0.1, now);
    },

    playDamageTaken(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      // Low descending tone — damage warning.
      playSweep(c, 180, 90, 0.4, 'sawtooth', 0.2, now);
    },

    playDeath(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      // Long low descending rumble.
      playSweep(c, 150, 40, 1.0, 'sawtooth', 0.25, now);
      playNoiseBurst(c, 0.4, 0.25, now);
    },

    playRespawn(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      // Ascending arpeggio.
      playTone(c, 523, 'sine', 0.15, 0.18, now);
      playTone(c, 659, 'sine', 0.15, 0.18, now + 0.12);
      playTone(c, 784, 'sine', 0.25, 0.2, now + 0.24);
    },

    playPickup(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      // Bright high chime.
      playTone(c, 1047, 'sine', 0.2, 0.18, now);
      playTone(c, 1319, 'sine', 0.2, 0.14, now + 0.08);
    },

    playHeadshotSound(): void {
      if (destroyed) return;
      const c = context();
      const now = c.currentTime;
      // Bone-crunch: a low, rapidly descending sweep (the "crunch") layered
      // with a short noise burst for texture. Low pitch and moderate volume so
      // it is impactful but not painful.
      playSweep(c, 220, 55, 0.3, 'sawtooth', 0.18, now);
      playNoiseBurst(c, 0.1, 0.12, now);
    },

    destroy(): void {
      destroyed = true;
      if (audioContext && audioContext.state !== 'closed') {
        void audioContext.close();
      }
      audioContext = null;
    },
  };
}
