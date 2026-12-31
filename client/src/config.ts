/**
 * Central client-side tuning configuration.
 *
 * Edit values here rather than hardcoding them in camera, weapon or renderer
 * modules. Server-authoritative gameplay values (movement, health, damage,
 * fire rate, collision) live in the Rust simulation config/constants; values
 * below are client input, presentation, or protocol-mirrored visual settings.
 */
export interface ClientConfig {
  camera: {
    /** Vertical field of view in degrees. */
    fovYDegrees: number;
    /** Mouse-look scale in radians per mouse-count. */
    lookSensitivity: number;
    /** Camera/eye height above the player's feet, in metres. */
    eyeHeightM: number;
    /** Minimum (downward) camera pitch in radians. */
    minPitchRadians: number;
    /** Maximum (upward) camera pitch in radians. */
    maxPitchRadians: number;
    /** Camera X/Z clamp margin from arena walls, in metres. */
    arenaEdgeMarginM: number;
  };
  weapons: {
    /** Client-side fire spam guard; server cadence remains authoritative. */
    fireInputCooldownMs: number;
    nailgun: {
      /** Projectile speed; must match the authoritative server config. */
      projectileSpeedMps: number;
      /** Cosmetic projectile lifetime in milliseconds. */
      cosmeticLifetimeMs: number;
      /** Cosmetic collision padding; must match server collision radius. */
      collisionRadiusM: number;
    };
    railgun: {
      /** Cosmetic beam trace lifetime in milliseconds. */
      traceDurationMs: number;
    };
  };
}

export const CLIENT_CONFIG = {
  camera: {
    fovYDegrees: 70,
    lookSensitivity: 0.0015,
    eyeHeightM: 1.6,
    minPitchRadians: -1.35,
    maxPitchRadians: 1.35,
    arenaEdgeMarginM: 0.5,
  },
  weapons: {
    fireInputCooldownMs: 100,
    nailgun: {
      projectileSpeedMps: 30,
      cosmeticLifetimeMs: 2000,
      collisionRadiusM: 0.15,
    },
    railgun: {
      traceDurationMs: 1000,
    },
  },
} as const satisfies ClientConfig;
