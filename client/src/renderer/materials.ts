/** Procedural arena material textures.
 *
 * Textures are generated locally and deterministically so the client has no
 * external image dependencies. The data is plain RGBA and can be uploaded
 * directly to regl textures.
 */

import type { Regl } from 'regl';

export const MATERIAL_TEXTURE_SIZE = 256;

export type ReglTexture = ReturnType<Regl['texture']>;

export interface ArenaMaterials {
  wood: ReglTexture;
  metal: ReglTexture;
  cover: ReglTexture;
  destroy(): void;
}

function clampByte(value: number): number {
  return Math.max(0, Math.min(255, Math.round(value)));
}

/** Deterministic integer hash in [0, 1]. */
function hash(x: number, y: number): number {
  let n = (x * 374761393 + y * 668265263) | 0;
  n = (n ^ (n >>> 13)) | 0;
  n = Math.imul(n, 1274126177);
  n = (n ^ (n >>> 16)) >>> 0;
  return n / 4294967295;
}

/** Warm wooden planks with grain, seams and small deterministic knots. */
export function createWoodPixels(
  size: number = MATERIAL_TEXTURE_SIZE,
): Uint8Array {
  const pixels = new Uint8Array(size * size * 4);
  const plankWidth = Math.max(16, Math.floor(size / 4));
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const plank = Math.floor(x / plankWidth);
      const localX = x % plankWidth;
      const grainWave =
        Math.sin(y * 0.085 + Math.sin(x * 0.05) * 2.2 + plank * 1.7) * 0.5 +
        0.5;
      const fineGrain = Math.sin(y * 0.31 + plank) * 0.5 + 0.5;
      const noise = hash(x, y) * 0.16;
      const seam = localX < 2 || localX > plankWidth - 2;
      const endSeam = (y + plank * 47) % 128 < 2;
      let red = 0.34 + grainWave * 0.12 + fineGrain * 0.035 + noise * 0.05;
      let green = 0.18 + grainWave * 0.07 + fineGrain * 0.02 + noise * 0.035;
      let blue = 0.075 + grainWave * 0.035 + noise * 0.02;
      if (seam || endSeam) {
        red *= 0.42;
        green *= 0.42;
        blue *= 0.42;
      }
      const index = (y * size + x) * 4;
      pixels[index] = clampByte(red * 255);
      pixels[index + 1] = clampByte(green * 255);
      pixels[index + 2] = clampByte(blue * 255);
      pixels[index + 3] = 255;
    }
  }
  return pixels;
}

/** Brushed dark sheet metal with panel seams and rivets. */
export function createMetalPixels(
  size: number = MATERIAL_TEXTURE_SIZE,
): Uint8Array {
  const pixels = new Uint8Array(size * size * 4);
  const panel = Math.max(32, Math.floor(size / 2));
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const localX = x % panel;
      const localY = y % panel;
      const brushed = Math.sin(y * 1.7 + hash(x, 0) * 8.0) * 0.012;
      const noise = (hash(x, y) - 0.5) * 0.035;
      let value = 0.32 + brushed + noise;
      const seam = localX < 2 || localY < 2;
      const edgeHighlight = localX === 2 || localY === 2;
      if (seam) {
        value *= 0.38;
      } else if (edgeHighlight) {
        value += 0.12;
      }
      const rivet =
        (localX === 8 || localX === panel - 9) &&
        (localY === 8 || localY === panel - 9);
      if (rivet) {
        value += 0.28;
      }
      const index = (y * size + x) * 4;
      pixels[index] = clampByte(value * 0.92 * 255);
      pixels[index + 1] = clampByte(value * 0.98 * 255);
      pixels[index + 2] = clampByte(value * 1.06 * 255);
      pixels[index + 3] = 255;
    }
  }
  return pixels;
}

/** Dark-green brushed metal with panel seams, rivets and fine grain. */
export function createDarkGreenPixels(
  size: number = MATERIAL_TEXTURE_SIZE,
): Uint8Array {
  const pixels = new Uint8Array(size * size * 4);
  const panel = Math.max(32, Math.floor(size / 2));
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const localX = x % panel;
      const localY = y % panel;
      const brushed = Math.sin(y * 1.6 + hash(x, 0) * 5.0) * 0.012;
      const noise = (hash(x, y) - 0.5) * 0.035;
      const seam = localX < 2 || localY < 2;
      const edgeHighlight = localX === 2 || localY === 2;
      const rivet =
        (localX === 8 || localX === panel - 9) &&
        (localY === 8 || localY === panel - 9);
      let red = 0.045 + brushed * 0.4 + noise * 0.4;
      let green = 0.17 + brushed + noise;
      let blue = 0.085 + brushed * 0.55 + noise * 0.55;
      if (seam) {
        red *= 0.42;
        green *= 0.42;
        blue *= 0.42;
      } else if (edgeHighlight) {
        red += 0.012;
        green += 0.04;
        blue += 0.018;
      }
      if (rivet) {
        red += 0.05;
        green += 0.085;
        blue += 0.045;
      }
      const index = (y * size + x) * 4;
      pixels[index] = clampByte(red * 255);
      pixels[index + 1] = clampByte(green * 255);
      pixels[index + 2] = clampByte(blue * 255);
      pixels[index + 3] = 255;
    }
  }
  return pixels;
}

/** Creates the wood, sheet-metal and dark-green cover textures. */
export function createArenaMaterials(regl: Regl): ArenaMaterials {
  const makeTexture = (data: Uint8Array): ReglTexture =>
    regl.texture({
      data,
      width: MATERIAL_TEXTURE_SIZE,
      height: MATERIAL_TEXTURE_SIZE,
      mag: 'linear',
      min: 'linear mipmap linear',
      wrap: 'repeat',
      mipmap: true,
    });
  const wood = makeTexture(createWoodPixels());
  const metal = makeTexture(createMetalPixels());
  const cover = makeTexture(createDarkGreenPixels());
  return {
    wood,
    metal,
    cover,
    destroy(): void {
      wood.destroy();
      metal.destroy();
      cover.destroy();
    },
  };
}
