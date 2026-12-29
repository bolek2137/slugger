import { describe, expect, it } from 'vitest';
import { advanceProjectile } from './projectileMotion';
import type { ProjectileMotion } from './projectileMotion';

function projectile(): ProjectileMotion {
  return {
    position: [1, 2, 3],
    velocity: [30, -6, 12],
  };
}

describe('cosmetic projectile motion', () => {
  it('uses the measured frame delta', () => {
    const shot = projectile();
    advanceProjectile(shot, 0.5);
    expect(shot.position).toEqual([16, -1, 9]);
  });

  it('travels the same distance at 30, 60 and 144 Hz', () => {
    const rates = [30, 60, 144];
    const distances = rates.map((hz) => {
      const shot = projectile();
      const frames = hz / 2;
      for (let frame = 0; frame < frames; frame += 1) {
        advanceProjectile(shot, 1 / hz);
      }
      return shot.position;
    });

    for (const position of distances.slice(1)) {
      expect(position[0]).toBeCloseTo(distances[0][0], 8);
      expect(position[1]).toBeCloseTo(distances[0][1], 8);
      expect(position[2]).toBeCloseTo(distances[0][2], 8);
    }
  });

  it('does not move backwards for invalid or negative deltas', () => {
    const shot = projectile();
    const before = [...shot.position];
    advanceProjectile(shot, -1);
    advanceProjectile(shot, Number.NaN);
    expect(shot.position).toEqual(before);
  });
});
