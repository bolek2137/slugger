/** Frame-pacing helpers for presentation only.
 *
 * These functions measure browser frame timing. They never drive gameplay
 * simulation, network cadence or authoritative state.
 */

export interface FpsMeter {
  /** Records a frame timestamp and returns a new FPS value when a window closes. */
  sample(nowMs: number): number | null;
  reset(): void;
}

export interface FpsMeterOptions {
  /** Measurement/display window in milliseconds. */
  windowMs?: number;
}

/**
 * Creates a windowed FPS meter.
 *
 * FPS is the number of animation frames observed over a complete time window,
 * not a noisy per-frame instantaneous value. A value is returned at most once
 * per window so callers can throttle DOM writes naturally.
 */
export function createFpsMeter(options: FpsMeterOptions = {}): FpsMeter {
  const windowMs = options.windowMs ?? 500;
  if (!Number.isFinite(windowMs) || windowMs <= 0) {
    throw new RangeError('FPS window must be a positive finite duration');
  }

  let windowStartMs: number | null = null;
  let framesInWindow = 0;

  return {
    sample(nowMs: number): number | null {
      if (!Number.isFinite(nowMs)) {
        return null;
      }
      if (windowStartMs === null || nowMs < windowStartMs) {
        windowStartMs = nowMs;
        framesInWindow = 0;
        return null;
      }

      framesInWindow += 1;
      const elapsedMs = nowMs - windowStartMs;
      if (elapsedMs < windowMs) {
        return null;
      }

      const fps = (framesInWindow * 1000) / elapsedMs;
      windowStartMs = nowMs;
      framesInWindow = 0;
      return fps;
    },

    reset(): void {
      windowStartMs = null;
      framesInWindow = 0;
    },
  };
}

/** Converts a frame timestamp pair into a bounded presentation delta. */
export function measuredDeltaSeconds(
  nowMs: number,
  previousMs: number,
  maximumSeconds = 0.1,
): number {
  if (!Number.isFinite(nowMs) || !Number.isFinite(previousMs)) {
    return 0;
  }
  return Math.min(Math.max((nowMs - previousMs) / 1000, 0), maximumSeconds);
}
