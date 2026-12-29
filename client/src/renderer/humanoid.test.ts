import { describe, expect, it } from 'vitest';
import {
  createCubeGeometry,
  HUMANOID_PARTS,
  rotateOffset,
  shadeColor,
} from './humanoid';

describe('humanoid model', () => {
  it('uses a multi-part silhouette with both structured and smooth parts', () => {
    expect(HUMANOID_PARTS.length).toBeGreaterThan(15);
    expect(HUMANOID_PARTS.some((part) => part.shape === 'box')).toBe(true);
    expect(HUMANOID_PARTS.some((part) => part.shape === 'ellipsoid')).toBe(
      true,
    );
    expect(HUMANOID_PARTS.some((part) => part.color === 'visor')).toBe(true);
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
      expect(part.offset[1]).toBeGreaterThanOrEqual(0);
      expect(part.offset[1]).toBeLessThan(2);
    }
  });

  it('rotates offsets around the player for movement-facing models', () => {
    expect(rotateOffset([0, 0, -1], 0)).toEqual([0, 0, -1]);
    const rotated = rotateOffset([0, 0, -1], Math.PI / 2);
    expect(rotated[0]).toBeCloseTo(-1, 6);
    expect(rotated[2]).toBeCloseTo(0, 6);
  });

  it('shades team colors without leaving the valid color range', () => {
    expect(shadeColor([1, 0.5, 0.25], 0.5)).toEqual([0.5, 0.25, 0.125]);
    expect(shadeColor([1, 0.5, 0.25], 2)).toEqual([1, 1, 0.5]);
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
