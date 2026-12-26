import { describe, expect, it } from 'vitest';
import {
  CLEAR_COLOR,
  formatInitError,
  FRAGMENT_SHADER,
  TRIANGLE_COLORS,
  TRIANGLE_POSITIONS,
  TRIANGLE_VERTEX_COUNT,
  VERTEX_SHADER,
} from './scene';

describe('test scene data', () => {
  it('uses GLSL ES 3.00 shaders', () => {
    expect(VERTEX_SHADER.startsWith('#version 300 es\n')).toBe(true);
    expect(FRAGMENT_SHADER.startsWith('#version 300 es\n')).toBe(true);
  });

  it('has consistent triangle buffers', () => {
    expect(TRIANGLE_VERTEX_COUNT).toBe(3);
    expect(TRIANGLE_POSITIONS.length).toBe(TRIANGLE_VERTEX_COUNT * 2);
    expect(TRIANGLE_COLORS.length).toBe(TRIANGLE_VERTEX_COUNT * 3);
    expect(CLEAR_COLOR).toHaveLength(4);
  });
});

describe('formatInitError', () => {
  it('uses Error messages, strings and fallback descriptions', () => {
    expect(formatInitError(new Error('no webgl2'))).toBe('no webgl2');
    expect(formatInitError('context blocked')).toBe('context blocked');
    expect(formatInitError(undefined)).toBe('undefined');
  });
});
