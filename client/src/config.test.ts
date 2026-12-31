import { describe, expect, it } from 'vitest';
import { CLIENT_CONFIG } from './config';
import { PROJECTILE_COLLISION_RADIUS } from './renderer/projectileMotion';
import { RAILGUN_TRACE_DURATION_MS } from './combat/feedback';

describe('client tuning configuration', () => {
  it('exposes valid camera bounds and mouse sensitivity', () => {
    expect(CLIENT_CONFIG.camera.lookSensitivity).toBeGreaterThan(0);
    expect(Number.isFinite(CLIENT_CONFIG.camera.lookSensitivity)).toBe(true);
    expect(CLIENT_CONFIG.camera.minPitchRadians).toBeLessThan(0);
    expect(CLIENT_CONFIG.camera.maxPitchRadians).toBeGreaterThan(0);
    expect(CLIENT_CONFIG.camera.eyeHeightM).toBeGreaterThan(0);
  });

  it('keeps weapon presentation values wired to the central config', () => {
    expect(PROJECTILE_COLLISION_RADIUS).toBe(
      CLIENT_CONFIG.weapons.nailgun.collisionRadiusM,
    );
    expect(RAILGUN_TRACE_DURATION_MS).toBe(
      CLIENT_CONFIG.weapons.railgun.traceDurationMs,
    );
    expect(CLIENT_CONFIG.weapons.nailgun.projectileSpeedMps).toBe(30);
    expect(CLIENT_CONFIG.weapons.nailgun.cosmeticLifetimeMs).toBe(2000);
  });
});
