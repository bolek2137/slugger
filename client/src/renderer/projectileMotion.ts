/** Cosmetic projectile integration. Server projectiles remain authoritative. */

export interface ProjectileMotion {
  position: [number, number, number];
  velocity: [number, number, number];
}

/** Advances a cosmetic projectile by a measured presentation delta. */
export function advanceProjectile(
  projectile: ProjectileMotion,
  deltaSeconds: number,
): void {
  const dt =
    Number.isFinite(deltaSeconds) && deltaSeconds > 0 ? deltaSeconds : 0;
  projectile.position[0] += projectile.velocity[0] * dt;
  projectile.position[1] += projectile.velocity[1] * dt;
  projectile.position[2] += projectile.velocity[2] * dt;
}
