import { describe, expect, it } from 'vitest';
import {
  createCubeGeometry,
  HUMANOID_PARTS,
  modelYawForAim,
  rotateOffset,
  shadeColor,
  WALK_BLEND_RESPONSE_PER_S,
  WALK_PHASE_RATE_RAD_S,
  walkOffsetForPart,
} from './humanoid';

describe('humanoid model', () => {
  it('uses a multi-part silhouette with both structured and smooth parts', () => {
    expect(HUMANOID_PARTS.length).toBeGreaterThan(15);
    expect(HUMANOID_PARTS.some((part) => part.shape === 'box')).toBe(true);
    expect(HUMANOID_PARTS.some((part) => part.shape === 'ellipsoid')).toBe(
      true,
    );
    expect(HUMANOID_PARTS.some((part) => part.color === 'visor')).toBe(false);
    expect(HUMANOID_PARTS.some((part) => part.color === 'eye')).toBe(true);
    expect(HUMANOID_PARTS.some((part) => part.color === 'skin')).toBe(true);
  });

  it('keeps every part finite, positive and within human proportions', () => {
    for (const part of HUMANOID_PARTS) {
      for (const axis of part.offset) {
        expect(Number.isFinite(axis)).toBe(true);
      }
      for (const axis of part.scale) {
        expect(Number.isFinite(axis)).toBe(true);
        expect(axis).toBeGreaterThan(0);
      }
      expect(part.offset[1]).toBeGreaterThan(-1);
      expect(part.offset[1]).toBeLessThan(2);
    }
  });

  it('rotates offsets around the player for movement-facing models', () => {
    expect(rotateOffset([0, 0, -1], 0)).toEqual([0, 0, -1]);
    const rotated = rotateOffset([0, 0, -1], Math.PI / 2);
    expect(rotated[0]).toBeCloseTo(-1, 6);
    expect(rotated[2]).toBeCloseTo(0, 6);
  });

  it('maps camera aim yaw to model-facing yaw', () => {
    expect(modelYawForAim(0)).toBeCloseTo(0);
    expect(modelYawForAim(Math.PI / 2)).toBe(-Math.PI / 2);
  });

  it('shades team colors without leaving the valid color range', () => {
    expect(shadeColor([1, 0.5, 0.25], 0.5)).toEqual([0.5, 0.25, 0.125]);
    expect(shadeColor([1, 0.5, 0.25], 2)).toEqual([1, 1, 0.5]);
  });

  it('puts both boots on the floor and eyes on the front of the head', () => {
    const boots = HUMANOID_PARTS.filter((part) => part.limb?.endsWith('Foot'));
    expect(boots).toHaveLength(2);
    for (const boot of boots) {
      expect(boot.offset[1] - boot.scale[1] / 2).toBeCloseTo(-0.75, 6);
    }

    const eyes = HUMANOID_PARTS.filter((part) => part.color === 'eye');
    expect(eyes).toHaveLength(2);
    for (const eye of eyes) {
      expect(eye.offset[2]).toBeLessThan(-0.3);
    }
  });

  it('swings opposite limbs while walking and returns to rest at idle', () => {
    const leftFoot = HUMANOID_PARTS.find((part) => part.limb === 'leftFoot')!;
    const rightFoot = HUMANOID_PARTS.find((part) => part.limb === 'rightFoot')!;

    expect(walkOffsetForPart(leftFoot, Math.PI / 2, 0)).toEqual([0, 0, 0]);
    const left = walkOffsetForPart(leftFoot, Math.PI / 2, 1);
    const right = walkOffsetForPart(rightFoot, Math.PI / 2, 1);
    expect(left[2]).toBeGreaterThan(0.2);
    expect(right[2]).toBeLessThan(-0.2);
    expect(left[1]).toBeGreaterThan(0);
  });

  it('uses a responsive walk cadence and blend rate', () => {
    expect(WALK_PHASE_RATE_RAD_S).toBe(14.4);
    expect(WALK_BLEND_RESPONSE_PER_S).toBe(16);
  });

  it('keeps the unit cube geometry contract', () => {
    const data = createCubeGeometry();
    expect(data.length).toBe(36 * 6);
    for (let offset = 0; offset < data.length; offset += 6) {
      const nx = data[offset + 3];
      const ny = data[offset + 4];
      const nz = data[offset + 5];
      expect(Math.hypot(nx, ny, nz)).toBeCloseTo(1, 6);
    }
  });
});
