/**
 * Generic firing-time weapon contract.
 *
 * A snapshot is captured once when a shot is accepted. Its world-space origin
 * and normalized direction never reference the live camera or shooter. All
 * weapon types (projectile, hitscan, future mechanics) derive their initial
 * state from this immutable value. Shooter velocity is deliberately absent so
 * movement after firing cannot affect the shot.
 */

import type { CameraState, Vec3 } from './contract';

export interface FiringSnapshot {
  /** World-space firing origin captured at the fire event. */
  readonly origin: Readonly<Vec3>;
  /** Normalized world-space firing direction captured at the fire event. */
  readonly direction: Readonly<Vec3>;
  /** Tuple form for renderer APIs. */
  originTuple(): [number, number, number];
  /** Tuple form for renderer APIs. */
  directionTuple(): [number, number, number];
  /** World-space point `distanceM` along the captured direction. */
  pointAt(distanceM: number): [number, number, number];
  /** World-space velocity along the captured direction at `speedMps`. */
  velocity(speedMps: number): [number, number, number];
}

function tuple(v: Readonly<Vec3>): [number, number, number] {
  return [v.x, v.y, v.z];
}

function makeSnapshot(origin: Vec3, direction: Vec3): FiringSnapshot {
  const frozenOrigin = Object.freeze({ ...origin });
  const frozenDirection = Object.freeze({ ...direction });
  return Object.freeze({
    origin: frozenOrigin,
    direction: frozenDirection,
    originTuple: () => tuple(frozenOrigin),
    directionTuple: () => tuple(frozenDirection),
    pointAt: (distanceM: number) =>
      [
        frozenOrigin.x + frozenDirection.x * distanceM,
        frozenOrigin.y + frozenDirection.y * distanceM,
        frozenOrigin.z + frozenDirection.z * distanceM,
      ] as [number, number, number],
    velocity: (speedMps: number) =>
      [
        frozenDirection.x * speedMps,
        frozenDirection.y * speedMps,
        frozenDirection.z * speedMps,
      ] as [number, number, number],
  });
}

/** Returns a unit vector for a non-zero finite world-space direction. */
export function normalizeFiringDirection(
  direction: Readonly<Vec3>,
): Readonly<Vec3> | null {
  if (
    !Number.isFinite(direction.x) ||
    !Number.isFinite(direction.y) ||
    !Number.isFinite(direction.z)
  ) {
    return null;
  }
  const lengthSquared =
    direction.x * direction.x +
    direction.y * direction.y +
    direction.z * direction.z;
  if (lengthSquared <= 0 || !Number.isFinite(lengthSquared)) {
    return null;
  }
  const inverseLength = 1 / Math.sqrt(lengthSquared);
  return Object.freeze({
    x: direction.x * inverseLength,
    y: direction.y * inverseLength,
    z: direction.z * inverseLength,
  });
}

/** Captures an explicit world-space ray, normalizing its direction. */
export function firingSnapshotFromWorldRay(
  origin: Readonly<Vec3>,
  direction: Readonly<Vec3>,
): FiringSnapshot | null {
  const normalized = normalizeFiringDirection(direction);
  return normalized ? makeSnapshot({ ...origin }, normalized) : null;
}

/**
 * Captures the current eye/camera state once. Later camera translation or
 * rotation cannot mutate the returned snapshot.
 */
export function captureFiringSnapshot(
  camera: Readonly<CameraState>,
): FiringSnapshot {
  const direction = cameraForward(camera.yaw, camera.pitch);
  return makeSnapshot(
    { x: camera.position.x, y: camera.position.y, z: camera.position.z },
    { x: direction[0], y: direction[1], z: direction[2] },
  );
}

/** Camera-forward direction: yaw 0 looks along -Z; positive pitch looks up. */
export function cameraForward(
  yaw: number,
  pitch: number,
): readonly [number, number, number] {
  const cosPitch = Math.cos(pitch);
  return [Math.sin(yaw) * cosPitch, Math.sin(pitch), -Math.cos(yaw) * cosPitch];
}
