import { describe, expect, it } from 'vitest';
import {
  cameraForward,
  mat4LookAt,
  mat4Multiply,
  mat4Perspective,
} from './math';

describe('camera math', () => {
  it('uses -Z as the forward direction at yaw zero', () => {
    expect(cameraForward(0, 0)).toEqual([0, 0, -1]);
    const [x, y, z] = cameraForward(Math.PI / 2, 0);
    expect(x).toBeCloseTo(1, 6);
    expect(y).toBeCloseTo(0, 6);
    expect(z).toBeCloseTo(0, 6);
  });

  it('builds finite perspective and view matrices', () => {
    const projection = mat4Perspective(
      new Float32Array(16),
      1.1,
      16 / 9,
      0.05,
      200,
    );
    const view = mat4LookAt(new Float32Array(16), 0, 6, 12, 0, 1, 0, 0, 1, 0);
    const combined = mat4Multiply(new Float32Array(16), projection, view);
    expect(Array.from(combined).every(Number.isFinite)).toBe(true);
    // eye=(0,6,12), center=(0,1,0) => view direction length=13,
    // view[14] = -(z·eye) = -(5/13*6 + 12/13*12) = -174/13
    expect(view[14]).toBeCloseTo(-174 / 13, 4);
    expect(projection[11]).toBe(-1);
  });
});
