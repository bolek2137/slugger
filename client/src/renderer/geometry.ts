import { DEFAULT_ARENA } from '../game/contract';
import type { ArenaConfig, RenderPlayer } from '../game/contract';

export const ARENA_VERTEX_FLOATS = 9;
export const GRID_VERTEX_FLOATS = 6;
export const SPHERE_VERTEX_FLOATS = 6;
export const PLAYER_INSTANCE_FLOATS = 6;

type Color = readonly [number, number, number];

function pushVertex(
  target: number[],
  x: number,
  y: number,
  z: number,
  nx: number,
  ny: number,
  nz: number,
  color: Color,
): void {
  target.push(x, y, z, nx, ny, nz, color[0], color[1], color[2]);
}

function pushQuad(
  target: number[],
  corners: readonly (readonly [number, number, number])[],
  normal: readonly [number, number, number],
  color: Color,
): void {
  const order = [0, 1, 2, 0, 2, 3];
  for (const index of order) {
    const corner = corners[index];
    pushVertex(
      target,
      corner[0],
      corner[1],
      corner[2],
      normal[0],
      normal[1],
      normal[2],
      color,
    );
  }
}

/** Builds the floor and four walls once; all surfaces use inward normals. */
export function createArenaGeometry(
  arena: Readonly<ArenaConfig> = DEFAULT_ARENA,
): Float32Array {
  const vertices: number[] = [];
  const h = arena.halfExtent;
  const height = arena.height;
  const floor: Color = [0.12, 0.18, 0.22];
  const wallA: Color = [0.28, 0.36, 0.44];
  const wallB: Color = [0.22, 0.3, 0.38];

  pushQuad(
    vertices,
    [
      [-h, 0, -h],
      [h, 0, -h],
      [h, 0, h],
      [-h, 0, h],
    ],
    [0, 1, 0],
    floor,
  );
  pushQuad(
    vertices,
    [
      [-h, 0, -h],
      [h, 0, -h],
      [h, height, -h],
      [-h, height, -h],
    ],
    [0, 0, 1],
    wallA,
  );
  pushQuad(
    vertices,
    [
      [h, 0, h],
      [-h, 0, h],
      [-h, height, h],
      [h, height, h],
    ],
    [0, 0, -1],
    wallB,
  );
  pushQuad(
    vertices,
    [
      [-h, 0, h],
      [-h, 0, -h],
      [-h, height, -h],
      [-h, height, h],
    ],
    [1, 0, 0],
    wallA,
  );
  pushQuad(
    vertices,
    [
      [h, 0, -h],
      [h, 0, h],
      [h, height, h],
      [h, height, -h],
    ],
    [-1, 0, 0],
    wallB,
  );
  return new Float32Array(vertices);
}

/** Static floor grid, rendered as cheap lines to make motion readable. */
export function createArenaGrid(
  arena: Readonly<ArenaConfig> = DEFAULT_ARENA,
  spacing = 4,
): Float32Array {
  const vertices: number[] = [];
  const h = arena.halfExtent;
  const color: Color = [0.2, 0.38, 0.45];
  const step = Math.max(1, Math.floor(spacing));
  const push = (x: number, z: number): void => {
    vertices.push(x, 0.01, z, color[0], color[1], color[2]);
  };
  for (let offset = -h; offset <= h; offset += step) {
    push(-h, offset);
    push(h, offset);
    push(offset, -h);
    push(offset, h);
  }
  return new Float32Array(vertices);
}

function pushSphereVertex(
  target: number[],
  theta: number,
  phi: number,
): void {
  const cosPhi = Math.cos(phi);
  const x = Math.cos(theta) * cosPhi;
  const y = Math.sin(phi);
  const z = Math.sin(theta) * cosPhi;
  target.push(x, y, z, x, y, z);
}

/** Unit sphere with interleaved position/normal data (6 floats per vertex). */
export function createSphereGeometry(
  slices = 24,
  stacks = 16,
): Float32Array {
  const safeSlices = Math.max(3, Math.floor(slices));
  const safeStacks = Math.max(2, Math.floor(stacks));
  const vertices: number[] = [];
  for (let stack = 0; stack < safeStacks; stack += 1) {
    const phi0 = -Math.PI / 2 + (Math.PI * stack) / safeStacks;
    const phi1 = -Math.PI / 2 + (Math.PI * (stack + 1)) / safeStacks;
    for (let slice = 0; slice < safeSlices; slice += 1) {
      const theta0 = (Math.PI * 2 * slice) / safeSlices;
      const theta1 = (Math.PI * 2 * (slice + 1)) / safeSlices;
      pushSphereVertex(vertices, theta0, phi0);
      pushSphereVertex(vertices, theta1, phi0);
      pushSphereVertex(vertices, theta1, phi1);
      pushSphereVertex(vertices, theta0, phi0);
      pushSphereVertex(vertices, theta1, phi1);
      pushSphereVertex(vertices, theta0, phi1);
    }
  }
  return new Float32Array(vertices);
}

/** Writes [position.xyz, color.rgb] per player into reusable storage. */
export function writePlayerInstances(
  target: Float32Array,
  players: readonly RenderPlayer[],
): number {
  const count = Math.min(
    players.length,
    Math.floor(target.length / PLAYER_INSTANCE_FLOATS),
  );
  for (let index = 0; index < count; index += 1) {
    const player = players[index];
    const offset = index * PLAYER_INSTANCE_FLOATS;
    target[offset] = player.position.x;
    target[offset + 1] = player.position.y;
    target[offset + 2] = player.position.z;
    target[offset + 3] = player.color[0];
    target[offset + 4] = player.color[1];
    target[offset + 5] = player.color[2];
  }
  return count;
}

export function sphereVertexCount(slices = 24, stacks = 16): number {
  return Math.max(3, Math.floor(slices)) * Math.max(2, Math.floor(stacks)) * 6;
}