import { describe, expect, it } from 'vitest';
import type { CameraState } from './contract';
import {
  cameraForward,
  captureFiringSnapshot,
  firingSnapshotFromWorldRay,
  normalizeFiringDirection,
} from './firing';
import { advanceProjectile } from '../renderer/projectileMotion';
import type { ProjectileMotion } from '../renderer/projectileMotion';

function cameraAt(
  position: { x: number; y: number; z: number },
  yaw: number,
  pitch: number,
): CameraState {
  return {
    position: { ...position },
    yaw,
    pitch,
    fovYRadians: Math.PI / 2,
  };
}

describe('generic firing-time snapshot', () => {
  it('captures camera origin and direction once', () => {
    const camera = cameraAt({ x: 1, y: 2.35, z: 3 }, Math.PI / 2, 0);
    const firing = captureFiringSnapshot(camera);

    camera.position = { x: 50, y: 20, z: -30 };
    camera.yaw = Math.PI;
    camera.pitch = 0.8;

    expect(firing.origin).toEqual({ x: 1, y: 2.35, z: 3 });
    expect(firing.direction.x).toBeCloseTo(1, 12);
    expect(firing.direction.y).toBeCloseTo(0, 12);
    expect(firing.direction.z).toBeCloseTo(0, 12);
    expect(firing.originTuple()).toEqual([1, 2.35, 3]);
  });

  it('derives projectile velocity only from the captured direction', () => {
    const camera = cameraAt({ x: 0, y: 1.6, z: 0 }, 0, 0);
    const firing = captureFiringSnapshot(camera);

    camera.yaw = Math.PI / 2;
    camera.position.x = 25;

    expect(firing.velocity(30)).toEqual([0, 0, -30]);
    expect(firing.pointAt(2)).toEqual([0, 1.6, -2]);
  });

  it('normalizes explicit world rays for hitscan or projectile weapons', () => {
    const firing = firingSnapshotFromWorldRay(
      { x: 2, y: 1, z: -3 },
      { x: 0, y: 0, z: -5 },
    );
    expect(firing).not.toBeNull();
    expect(firing?.originTuple()).toEqual([2, 1, -3]);
    expect(firing?.directionTuple()).toEqual([0, 0, -1]);
    expect(firing?.pointAt(4)).toEqual([2, 1, -7]);
  });

  it('rejects invalid directions', () => {
    expect(normalizeFiringDirection({ x: 0, y: 0, z: 0 })).toBeNull();
    expect(normalizeFiringDirection({ x: Number.NaN, y: 0, z: 1 })).toBeNull();
    expect(
      firingSnapshotFromWorldRay({ x: 0, y: 0, z: 0 }, { x: 0, y: 0, z: 0 }),
    ).toBeNull();
  });

  it('keeps a cosmetic projectile on the captured world path after camera motion', () => {
    const camera = cameraAt({ x: 0, y: 1.6, z: 0 }, 0, 0);
    const firing = captureFiringSnapshot(camera);
    const shot: ProjectileMotion = {
      position: firing.originTuple(),
      velocity: firing.velocity(30),
    };

    camera.position = { x: 8, y: 3, z: 5 };
    camera.yaw = Math.PI;
    camera.pitch = 0.7;
    for (let frame = 0; frame < 60; frame += 1) {
      expect(advanceProjectile(shot, 1 / 60)).toBe(true);
    }

    expect(shot.position[0]).toBeCloseTo(0, 10);
    expect(shot.position[1]).toBeCloseTo(1.6, 10);
    expect(shot.position[2]).toBeCloseTo(-30, 10);
    expect(shot.velocity).toEqual([0, 0, -30]);
  });

  it('keeps cameraForward compatible with the renderer API', () => {
    expect(cameraForward(0, 0)).toEqual([0, 0, -1]);
    const [x, y, z] = cameraForward(Math.PI / 2, 0);
    expect(x).toBeCloseTo(1, 12);
    expect(y).toBeCloseTo(0, 12);
    expect(z).toBeCloseTo(0, 12);
  });
});
