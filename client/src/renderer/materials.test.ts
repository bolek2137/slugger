import { describe, expect, it } from 'vitest';
import {
  createDarkGreenPixels,
  createMetalPixels,
  createWoodPixels,
  MATERIAL_TEXTURE_SIZE,
} from './materials';

describe('procedural arena materials', () => {
  it('creates deterministic RGBA wood, metal and dark-green cover textures', () => {
    const wood = createWoodPixels(64);
    const metal = createMetalPixels(64);
    const cover = createDarkGreenPixels(64);

    expect(wood).toHaveLength(64 * 64 * 4);
    expect(metal).toHaveLength(64 * 64 * 4);
    expect(cover).toHaveLength(64 * 64 * 4);
    expect(wood).toEqual(createWoodPixels(64));
    expect(metal).toEqual(createMetalPixels(64));
    expect(cover).toEqual(createDarkGreenPixels(64));
    expect(wood[3]).toBe(255);
    expect(metal[3]).toBe(255);
    expect(cover[3]).toBe(255);
  });

  it('contains visible grain/panel/brushed variation instead of flat colors', () => {
    for (const pixels of [
      createWoodPixels(),
      createMetalPixels(),
      createDarkGreenPixels(),
    ]) {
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

  it('gives cover a dark green metal color', () => {
    const cover = createDarkGreenPixels(64);
    let red = 0;
    let green = 0;
    let blue = 0;
    for (let index = 0; index < cover.length; index += 4) {
      red += cover[index];
      green += cover[index + 1];
      blue += cover[index + 2];
    }
    expect(green).toBeGreaterThan(red);
    expect(green).toBeGreaterThan(blue);
    expect(green / (64 * 64)).toBeLessThan(130);
  });
});
