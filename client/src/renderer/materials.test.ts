import { describe, expect, it } from 'vitest';
import {
  createCopperPixels,
  createMetalPixels,
  createWoodPixels,
  MATERIAL_TEXTURE_SIZE,
} from './materials';

describe('procedural arena materials', () => {
  it('creates deterministic RGBA wood, metal and copper textures', () => {
    const wood = createWoodPixels(64);
    const metal = createMetalPixels(64);
    const copper = createCopperPixels(64);

    expect(wood).toHaveLength(64 * 64 * 4);
    expect(metal).toHaveLength(64 * 64 * 4);
    expect(copper).toHaveLength(64 * 64 * 4);
    expect(wood).toEqual(createWoodPixels(64));
    expect(metal).toEqual(createMetalPixels(64));
    expect(copper).toEqual(createCopperPixels(64));
    expect(wood[3]).toBe(255);
    expect(metal[3]).toBe(255);
    expect(copper[3]).toBe(255);
  });

  it('contains visible grain/panel/brushed variation instead of flat colors', () => {
    for (const pixels of [
      createWoodPixels(),
      createMetalPixels(),
      createCopperPixels(),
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

  it('gives copper a warm red-dominant metal color', () => {
    const copper = createCopperPixels(64);
    let red = 0;
    let green = 0;
    let blue = 0;
    for (let index = 0; index < copper.length; index += 4) {
      red += copper[index];
      green += copper[index + 1];
      blue += copper[index + 2];
    }
    expect(red).toBeGreaterThan(green);
    expect(green).toBeGreaterThan(blue);
  });
});
