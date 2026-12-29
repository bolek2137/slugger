import { describe, expect, it } from 'vitest';
import type { PlayerSnapshot, WorldSnapshot } from '../game/contract';
import {
  createSnapshotInterpolator,
  MAX_EXTRAPOLATION_MS,
} from './snapshotInterpolator';

const TICK_RATE = 120;
const TICK_MS = 1000 / TICK_RATE;
const ARRIVAL_EPOCH_MS = 1000;

function player(
  playerId: number,
  x: number,
  overrides: Partial<PlayerSnapshot> = {},
): PlayerSnapshot {
  return {
    playerId,
    name: `player-${playerId}`,
    position: { x, y: 0, z: 0 },
    velocity: { x: 6, y: 0, z: 0 },
    lifecycle: 'active',
    health: 100,
    score: 0,
    sleepingStartTick: null,
    lastInputSequence: null,
    aimYaw: 0,
    ...overrides,
  };
}

function snapshot(
  serverTick: number,
  snapshotSequence: number,
  players: readonly PlayerSnapshot[],
): WorldSnapshot {
  return { serverTick, snapshotSequence, players };
}

function arrivalForTick(tick: number, jitterMs = 0): number {
  return ARRIVAL_EPOCH_MS + tick * TICK_MS + jitterMs;
}

function nowForTargetTick(targetTick: number, delayMs = 100): number {
  return ARRIVAL_EPOCH_MS + delayMs + targetTick * TICK_MS;
}

describe('snapshot interpolator timing', () => {
  it('interpolates on the server-tick timeline with constant latency', () => {
    const interpolator = createSnapshotInterpolator();
    for (let tick = 0; tick <= 12; tick += 4) {
      interpolator.push(
        snapshot(tick, tick / 4 + 1, [player(1, tick * 0.05)]),
        arrivalForTick(tick),
      );
    }

    expect(interpolator.sample(nowForTargetTick(2))[0].position.x).toBeCloseTo(
      0.1,
      8,
    );
    expect(interpolator.sample(nowForTargetTick(6))[0].position.x).toBeCloseTo(
      0.3,
      8,
    );
    expect(interpolator.sample(nowForTargetTick(10))[0].position.x).toBeCloseTo(
      0.5,
      8,
    );
  });

  it('keeps per-frame speed stable when arrival times jitter', () => {
    const interpolator = createSnapshotInterpolator({ bufferSize: 64 });
    const jitterMs = [
      0, 25, -15, 30, -5, 20, 35, -10, 15, 25, -20, 30, 5, -25, 20, 35, -10, 15,
      -5, 25, 30, -15, 20, -20, 10, 35, -5, 25, 15, -10, 30, -25, 20,
    ];
    for (let index = 0; index < jitterMs.length; index += 1) {
      const tick = index * 4;
      interpolator.push(
        snapshot(tick, index + 1, [player(1, tick * 0.05)]),
        arrivalForTick(tick, jitterMs[index]),
      );
    }

    const positions: number[] = [];
    for (let frame = 0; frame < 60; frame += 1) {
      const targetTick = 2 + frame * 2;
      positions.push(
        interpolator.sample(nowForTargetTick(targetTick))[0].position.x,
      );
    }

    const deltas = positions.slice(1).map((x, index) => x - positions[index]);
    expect(Math.min(...deltas)).toBeGreaterThan(0.075);
    expect(Math.max(...deltas)).toBeLessThan(0.125);
  });

  it('briefly extrapolates a late next snapshot instead of freezing', () => {
    const interpolator = createSnapshotInterpolator();
    interpolator.push(snapshot(0, 1, [player(1, 0)]), arrivalForTick(0));
    interpolator.push(snapshot(4, 2, [player(1, 0.2)]), arrivalForTick(4));

    // Target tick 8 is one snapshot interval beyond the newest received tick.
    const sampled = interpolator.sample(nowForTargetTick(8));
    expect(sampled[0].position.x).toBeCloseTo(0.4, 8);
  });

  it('caps extrapolation during a long stall', () => {
    const interpolator = createSnapshotInterpolator();
    interpolator.push(snapshot(0, 1, [player(1, 0)]), arrivalForTick(0));
    interpolator.push(snapshot(4, 2, [player(1, 0.2)]), arrivalForTick(4));

    const targetTick = 4 + (MAX_EXTRAPOLATION_MS + 100) / TICK_MS;
    const sampled = interpolator.sample(nowForTargetTick(targetTick));
    expect(sampled[0].position.x).toBeCloseTo(
      0.2 + 6 * (MAX_EXTRAPOLATION_MS / 1000),
      8,
    );
  });

  it('uses the advertised server tick rate', () => {
    const interpolator = createSnapshotInterpolator({ tickRate: 60 });
    interpolator.push(snapshot(0, 1, [player(1, 0)]), ARRIVAL_EPOCH_MS);
    interpolator.push(
      snapshot(2, 2, [player(1, 0.2)]),
      ARRIVAL_EPOCH_MS + 1000 / 30,
    );

    const now = ARRIVAL_EPOCH_MS + 100 + 1000 / 60;
    expect(interpolator.sample(now)[0].position.x).toBeCloseTo(0.1, 8);
  });
});

describe('snapshot interpolator buffer behavior', () => {
  it('returns no players before the first snapshot', () => {
    const interpolator = createSnapshotInterpolator();
    expect(interpolator.sample(0)).toEqual([]);
  });

  it('holds the oldest sample at startup without extrapolating backwards', () => {
    const interpolator = createSnapshotInterpolator();
    interpolator.push(snapshot(12, 1, [player(1, 0.6)]), arrivalForTick(12));
    expect(interpolator.sample(0)[0].position.x).toBe(0.6);
  });

  it('rejects stale and duplicate snapshots', () => {
    const interpolator = createSnapshotInterpolator();
    interpolator.push(snapshot(4, 1, [player(1, 0.2)]), arrivalForTick(4));
    interpolator.push(snapshot(4, 2, [player(1, 99)]), arrivalForTick(4));
    interpolator.push(snapshot(3, 3, [player(1, 99)]), arrivalForTick(3));

    expect(interpolator.size).toBe(1);
    expect(interpolator.sample(nowForTargetTick(4))[0].position.x).toBeCloseTo(
      0.2,
      8,
    );
  });

  it('bounds the buffer size', () => {
    const interpolator = createSnapshotInterpolator({ bufferSize: 2 });
    for (let index = 0; index < 3; index += 1) {
      const tick = index * 4;
      interpolator.push(
        snapshot(tick, index + 1, [player(1, tick * 0.05)]),
        arrivalForTick(tick),
      );
    }

    expect(interpolator.size).toBe(2);
    expect(interpolator.sample(nowForTargetTick(4))[0].position.x).toBeCloseTo(
      0.2,
      8,
    );
  });

  it('handles players joining between snapshots', () => {
    const interpolator = createSnapshotInterpolator();
    interpolator.push(snapshot(0, 1, [player(1, 0)]), arrivalForTick(0));
    interpolator.push(
      snapshot(4, 2, [player(1, 0.2), player(2, 5)]),
      arrivalForTick(4),
    );

    const sampled = interpolator.sample(nowForTargetTick(2));
    expect(sampled.map((entry) => entry.playerId)).toEqual([1, 2]);
    expect(sampled[0].position.x).toBeCloseTo(0.1, 8);
    expect(sampled[1].position.x).toBe(5);
  });

  it('clears buffered timing state', () => {
    const interpolator = createSnapshotInterpolator();
    interpolator.push(snapshot(0, 1, [player(1, 0)]), arrivalForTick(0));
    interpolator.clear();

    expect(interpolator.size).toBe(0);
    expect(interpolator.sample(1000)).toEqual([]);
  });
});
