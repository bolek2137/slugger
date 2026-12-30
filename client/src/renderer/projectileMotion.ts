/** Cosmetic projectile integration. Server projectiles remain authoritative. */

import type { ObstacleBox } from '../game/contract';

export interface ProjectileMotion {
  position: [number, number, number];
  velocity: [number, number, number];
}

/** Radius used by the authoritative projectile collision, in metres. */
export const PROJECTILE_COLLISION_RADIUS = 0.15;

/** Builds a projectile velocity that inherits the shooter's horizontal motion. */
export function projectileVelocity(
  direction: readonly [number, number, number],
  speed: number,
  shooterVelocity: readonly [number, number, number],
): [number, number, number] {
  return [
    direction[0] * speed + shooterVelocity[0],
    direction[1] * speed,
    direction[2] * speed + shooterVelocity[2],
  ];
}

/**
 * Returns the first padded box-segment intersection fraction in [0, 1].
 * Matches the server's `ray_box_interval` semantics for projectile travel.
 */
export function firstObstacleHit(
  start: readonly [number, number, number],
  end: readonly [number, number, number],
  obstacles: readonly ObstacleBox[],
  padding: number,
): number | null {
  const dx = end[0] - start[0];
  const dy = end[1] - start[1];
  const dz = end[2] - start[2];
  let best: number | null = null;
  for (const obstacle of obstacles) {
    const min = [
      obstacle.min.x - padding,
      obstacle.min.y - padding,
      obstacle.min.z - padding,
    ];
    const max = [
      obstacle.max.x + padding,
      obstacle.max.y + padding,
      obstacle.max.z + padding,
    ];
    let enter = -Infinity;
    let exit = Infinity;
    let intersects = true;
    const axes = [
      [start[0], dx, min[0], max[0]],
      [start[1], dy, min[1], max[1]],
      [start[2], dz, min[2], max[2]],
    ] as const;
    for (const [origin, delta, lo, hi] of axes) {
      if (Math.abs(delta) < Number.EPSILON) {
        if (origin < lo || origin > hi) {
          intersects = false;
          break;
        }
        continue;
      }
      const inv = 1 / delta;
      let t1 = (lo - origin) * inv;
      let t2 = (hi - origin) * inv;
      if (t1 > t2) [t1, t2] = [t2, t1];
      enter = Math.max(enter, t1);
      exit = Math.min(exit, t2);
      if (enter > exit) {
        intersects = false;
        break;
      }
    }
    if (!intersects || exit < 0) continue;
    const t = Math.max(enter, 0);
    if (t <= 1 && (best === null || t < best)) best = t;
  }
  return best;
}

/**
 * Advances a cosmetic projectile by a measured presentation delta.
 * Returns false when the segment hits an obstacle; the position is left at
 * the contact point so the caller can remove the visual.
 */
export function advanceProjectile(
  projectile: ProjectileMotion,
  deltaSeconds: number,
  obstacles: readonly ObstacleBox[] = [],
): boolean {
  const dt =
    Number.isFinite(deltaSeconds) && deltaSeconds > 0 ? deltaSeconds : 0;
  if (dt === 0) return true;
  const end: [number, number, number] = [
    projectile.position[0] + projectile.velocity[0] * dt,
    projectile.position[1] + projectile.velocity[1] * dt,
    projectile.position[2] + projectile.velocity[2] * dt,
  ];
  const hit = firstObstacleHit(
    projectile.position,
    end,
    obstacles,
    PROJECTILE_COLLISION_RADIUS,
  );
  if (hit !== null) {
    projectile.position[0] += (end[0] - projectile.position[0]) * hit;
    projectile.position[1] += (end[1] - projectile.position[1]) * hit;
    projectile.position[2] += (end[2] - projectile.position[2]) * hit;
    return false;
  }
  projectile.position[0] = end[0];
  projectile.position[1] = end[1];
  projectile.position[2] = end[2];
  return true;
}
