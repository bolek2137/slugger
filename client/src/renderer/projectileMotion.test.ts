import { describe, expect, it } from 'vitest';
import {
  advanceProjectile,
  firstObstacleHit,
  projectileVelocity,
} from './projectileMotion';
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
    expect(advanceProjectile(shot, 0.5)).toBe(true);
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

  it('inherits only the shooter horizontal velocity', () => {
    expect(projectileVelocity([0, 0, -1], 30, [7.2, -4, 3])).toEqual([
      7.2, 0, -27,
    ]);
  });

  it('keeps the aim-only velocity for a stationary shooter', () => {
    expect(projectileVelocity([0, 0, -1], 30, [0, 0, 0])).toEqual([0, 0, -30]);
  });

  it('inherits both horizontal axes during a diagonal strafe', () => {
    expect(projectileVelocity([0, 0, -1], 30, [3, 9, 4])).toEqual([3, 0, -26]);
  });

  it('stops at cover using the server-matching padded box', () => {
    const shot: ProjectileMotion = {
      position: [0, 1, 0],
      velocity: [10, 0, 0],
    };
    const obstacle = {
      min: { x: 2, y: 0, z: -1 },
      max: { x: 3, y: 2, z: 1 },
    };
    const alive = advanceProjectile(shot, 0.5, [obstacle]);
    expect(alive).toBe(false);
    expect(shot.position[0]).toBeCloseTo(1.85, 6);
    expect(shot.position[1]).toBeCloseTo(1, 6);
    expect(shot.position[2]).toBeCloseTo(0, 6);
  });

  it('removes a projectile that starts inside cover', () => {
    const shot: ProjectileMotion = {
      position: [2.5, 1, 0],
      velocity: [10, 0, 0],
    };
    const obstacle = {
      min: { x: 2, y: 0, z: -1 },
      max: { x: 3, y: 2, z: 1 },
    };
    expect(advanceProjectile(shot, 1 / 60, [obstacle])).toBe(false);
    expect(shot.position).toEqual([2.5, 1, 0]);
  });

  it('exposes the first obstacle hit fraction for shared semantics', () => {
    const hit = firstObstacleHit(
      [0, 1, 0],
      [5, 1, 0],
      [{ min: { x: 2, y: 0, z: -1 }, max: { x: 3, y: 2, z: 1 } }],
      0.15,
    );
    expect(hit).toBeCloseTo(0.37, 6);
  });
});
