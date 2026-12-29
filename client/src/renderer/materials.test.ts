import { describe, expect, it } from 'vitest';
import {
  createMetalPixels,
  createWoodPixels,
  MATERIAL_TEXTURE_SIZE,
} from './materials';

describe('procedural arena materials', () => {
  it('creates deterministic RGBA wood and metal textures', () => {
    const wood = createWoodPixels(64);
    const metal = createMetalPixels(64);

    expect(wood).toHaveLength(64 * 64 * 4);
    expect(metal).toHaveLength(64 * 64 * 4);
    expect(wood).toEqual(createWoodPixels(64));
    expect(metal).toEqual(createMetalPixels(64));
    expect(wood[3]).toBe(255);
    expect(metal[3]).toBe(255);
  });

  it('contains visible grain/panel variation instead of flat colors', () => {
    for (const pixels of [createWoodPixels(), createMetalPixels()]) {
      const colors = new Set<string>();
      for (let index = 0; index < pixels.length; index += 4) {
        colors.add(
          `${pixels[index]},${pixels[index + 1]},${pixels[index + 2]}`,
        );
      }
      expect(colors.size).toBeGreaterThan(32);
    }
    expect(MATERIAL_TEXTURE_SIZE).toBeGreaterThanOrEqual(64);
  });
});
