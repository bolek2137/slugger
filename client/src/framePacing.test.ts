import { describe, expect, it } from 'vitest';
import { createFpsMeter, measuredDeltaSeconds } from './framePacing';

describe('windowed FPS meter', () => {
  it('reports frames over a complete window instead of instantaneous FPS', () => {
    const meter = createFpsMeter({ windowMs: 500 });
    expect(meter.sample(1000)).toBeNull();

    let published: number | null = null;
    for (let frame = 1; frame <= 30; frame += 1) {
      published = meter.sample(1000 + (frame * 500) / 30);
    }

    expect(published).toBeCloseTo(60, 6);
  });

  it('publishes at most once per window', () => {
    const meter = createFpsMeter({ windowMs: 500 });
    meter.sample(0);
    let publications = 0;
    for (let frame = 1; frame <= 120; frame += 1) {
      if (meter.sample((frame * 500) / 60) !== null) {
        publications += 1;
      }
    }
    expect(publications).toBe(2);
  });

  it('handles reset and a backwards timestamp without a bogus rate', () => {
    const meter = createFpsMeter({ windowMs: 100 });
    meter.sample(500);
    meter.sample(600);
    expect(meter.sample(100)).toBeNull();
    expect(meter.sample(200)).toBeCloseTo(10, 6);
  });

  it('ignores non-finite timestamps', () => {
    const meter = createFpsMeter();
    expect(meter.sample(Number.NaN)).toBeNull();
    expect(meter.sample(0)).toBeNull();
    expect(meter.sample(Number.POSITIVE_INFINITY)).toBeNull();
  });
});

describe('measuredDeltaSeconds', () => {
  it('uses the measured frame interval', () => {
    expect(measuredDeltaSeconds(1100, 1000)).toBeCloseTo(0.1, 8);
    expect(measuredDeltaSeconds(1008.333, 1000)).toBeCloseTo(1 / 120, 4);
  });

  it('clamps negative and very large deltas', () => {
    expect(measuredDeltaSeconds(900, 1000)).toBe(0);
    expect(measuredDeltaSeconds(5000, 1000)).toBe(0.1);
    expect(measuredDeltaSeconds(5000, 1000, 0.05)).toBe(0.05);
  });

  it('returns zero for non-finite input', () => {
    expect(measuredDeltaSeconds(Number.NaN, 0)).toBe(0);
    expect(measuredDeltaSeconds(10, Number.POSITIVE_INFINITY)).toBe(0);
  });
});
