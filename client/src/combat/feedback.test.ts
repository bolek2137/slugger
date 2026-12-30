import { describe, expect, it, vi } from 'vitest';
import type { ShotResult } from '../game/contract';
import {
  applyConfirmedShotFeedback,
  applyPredictedRailgunFeedback,
  RAILGUN_TRACE_DURATION_MS,
} from './feedback';

function shot(overrides: Partial<ShotResult> = {}): ShotResult {
  return {
    type: 'shotResult',
    sequence: 1,
    shooterId: 1,
    weaponId: 'railgun',
    origin: { x: 1, y: 2, z: 3 },
    end: { x: 10, y: 2, z: 3 },
    hit: true,
    targetId: 2,
    serverTick: 100,
    ...overrides,
  };
}

describe('applyConfirmedShotFeedback', () => {
  it('renders and sounds a railgun trace from the same confirmed event', () => {
    const renderer = { spawnBeam: vi.fn() };
    const audio = { playRailgunFire: vi.fn() };

    expect(applyConfirmedShotFeedback(shot(), renderer, audio)).toBe(true);

    expect(renderer.spawnBeam).toHaveBeenCalledWith(
      [1, 2, 3],
      [10, 2, 3],
      RAILGUN_TRACE_DURATION_MS,
    );
    expect(audio.playRailgunFire).toHaveBeenCalledTimes(1);
  });

  it('does not play railgun feedback for other weapons', () => {
    const renderer = { spawnBeam: vi.fn() };
    const audio = { playRailgunFire: vi.fn() };

    expect(
      applyConfirmedShotFeedback(
        shot({ weaponId: 'nailgun' }),
        renderer,
        audio,
      ),
    ).toBe(false);

    expect(renderer.spawnBeam).not.toHaveBeenCalled();
    expect(audio.playRailgunFire).not.toHaveBeenCalled();
  });

  it('still renders the authoritative trace for a confirmed miss', () => {
    const renderer = { spawnBeam: vi.fn() };
    const audio = { playRailgunFire: vi.fn() };

    expect(
      applyConfirmedShotFeedback(
        shot({ hit: false, targetId: null }),
        renderer,
        audio,
      ),
    ).toBe(true);

    expect(renderer.spawnBeam).toHaveBeenCalledTimes(1);
    expect(audio.playRailgunFire).toHaveBeenCalledTimes(1);
  });

  it('can reconcile a predicted beam without replaying local sound', () => {
    const renderer = { spawnBeam: vi.fn() };
    const audio = { playRailgunFire: vi.fn() };

    expect(applyConfirmedShotFeedback(shot(), renderer, audio, false)).toBe(
      true,
    );

    expect(renderer.spawnBeam).toHaveBeenCalledTimes(1);
    expect(audio.playRailgunFire).not.toHaveBeenCalled();
  });

  it('plays immediate predicted local feedback and returns its beam id', () => {
    const renderer = { spawnBeam: vi.fn(() => 7) };
    const audio = { playRailgunFire: vi.fn() };

    const id = applyPredictedRailgunFeedback(
      renderer,
      audio,
      [1, 2, 3],
      [0, 0, -1],
    );

    expect(id).toBe(7);
    expect(renderer.spawnBeam).toHaveBeenCalledWith(
      [1, 2, 3],
      [1, 2, -97],
      RAILGUN_TRACE_DURATION_MS,
    );
    expect(audio.playRailgunFire).toHaveBeenCalledTimes(1);
  });
});
