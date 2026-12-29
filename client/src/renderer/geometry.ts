import { DEFAULT_ARENA } from '../game/contract';
import type { ArenaConfig, RenderPlayer } from '../game/contract';

export const ARENA_VERTEX_FLOATS = 9; // position(3) + normal(3) + uv(2) + material(1)
export const GRID_VERTEX_FLOATS = 6;
export const SPHERE_VERTEX_FLOATS = 6;
export const PLAYER_INSTANCE_FLOATS = 6;
export const LIGHT_VERTEX_FLOATS = 6;

type Color = readonly [number, number, number];
type UvMapper = (x: number, y: number, z: number) => readonly [number, number];

function pushVertex(
  target: number[],
  x: number,
  y: number,
  z: number,
  nx: number,
  ny: number,
  nz: number,
  u: number,
  v: number,
  material: number,
): void {
  target.push(x, y, z, nx, ny, nz, u, v, material);
}

function pushQuad(
  target: number[],
  corners: readonly (readonly [number, number, number])[],
  normal: readonly [number, number, number],
  material: number,
  uvFor: UvMapper,
): void {
  const order = [0, 1, 2, 0, 2, 3];
  for (const index of order) {
    const corner = corners[index];
    const [u, v] = uvFor(corner[0], corner[1], corner[2]);
    pushVertex(
      target,
      corner[0],
      corner[1],
      corner[2],
      normal[0],
      normal[1],
      normal[2],
      u,
      v,
      material,
    );
  }
}

/** Builds the floor and four walls once; all surfaces use inward normals.
 *
 * Material IDs: 0 = wood floor, 1 = sheet-metal walls. UVs are in metres /
 * texture-repeat units, so the procedural textures tile every 4 m.
 */
export function createArenaGeometry(
  arena: Readonly<ArenaConfig> = DEFAULT_ARENA,
): Float32Array {
  const vertices: number[] = [];
  const h = arena.halfExtent;
  const height = arena.height;
  const tile = (value: number): number => value / 4;

  pushQuad(
    vertices,
    [
      [-h, 0, -h],
      [h, 0, -h],
      [h, 0, h],
      [-h, 0, h],
    ],
    [0, 1, 0],
    0,
    (x, _y, z) => [tile(x + h), tile(z + h)],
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
    1,
    (x, y) => [tile(x + h), tile(y)],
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
    1,
    (x, y) => [tile(h - x), tile(y)],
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
    1,
    (_x, y, z) => [tile(z + h), tile(y)],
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
    1,
    (_x, y, z) => [tile(h - z), tile(y)],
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

function pushSphereVertex(target: number[], theta: number, phi: number): void {
  const cosPhi = Math.cos(phi);
  const x = Math.cos(theta) * cosPhi;
  const y = Math.sin(phi);
  const z = Math.sin(theta) * cosPhi;
  target.push(x, y, z, x, y, z);
}

/** Unit sphere with interleaved position/normal data (6 floats per vertex). */
export function createSphereGeometry(slices = 24, stacks = 16): Float32Array {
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

export interface IndustrialLightFixture {
  position: readonly [number, number, number];
  size: readonly [number, number, number];
}

/** Five ceiling-mounted industrial light fixtures. */
export function industrialLightFixtures(
  arena: Readonly<ArenaConfig> = DEFAULT_ARENA,
): IndustrialLightFixture[] {
  const offset = arena.halfExtent * 0.55;
  const y = arena.height - 0.6;
  const size: readonly [number, number, number] = [3.4, 0.22, 1.4];
  return [
    { position: [-offset, y, -offset], size },
    { position: [offset, y, -offset], size },
    { position: [-offset, y, offset], size },
    { position: [offset, y, offset], size },
    { position: [0, y, 0], size: [4.4, 0.22, 1.6] },
  ];
}

function pushColoredQuad(
  target: number[],
  corners: readonly (readonly [number, number, number])[],
  color: Color,
): void {
  const order = [0, 1, 2, 0, 2, 3];
  for (const index of order) {
    const corner = corners[index];
    target.push(corner[0], corner[1], corner[2], color[0], color[1], color[2]);
  }
}

function pushLightBox(
  target: number[],
  center: readonly [number, number, number],
  size: readonly [number, number, number],
  sideColor: Color,
  bottomColor: Color,
): void {
  const [cx, cy, cz] = center;
  const [sx, sy, sz] = size;
  const x0 = cx - sx / 2;
  const x1 = cx + sx / 2;
  const y0 = cy - sy / 2;
  const y1 = cy + sy / 2;
  const z0 = cz - sz / 2;
  const z1 = cz + sz / 2;

  pushColoredQuad(
    target,
    [
      [x0, y1, z0],
      [x1, y1, z0],
      [x1, y1, z1],
      [x0, y1, z1],
    ],
    sideColor,
  );
  pushColoredQuad(
    target,
    [
      [x0, y0, z0],
      [x0, y0, z1],
      [x1, y0, z1],
      [x1, y0, z0],
    ],
    bottomColor,
  );
  pushColoredQuad(
    target,
    [
      [x0, y0, z0],
      [x1, y0, z0],
      [x1, y1, z0],
      [x0, y1, z0],
    ],
    sideColor,
  );
  pushColoredQuad(
    target,
    [
      [x1, y0, z1],
      [x0, y0, z1],
      [x0, y1, z1],
      [x1, y1, z1],
    ],
    sideColor,
  );
  pushColoredQuad(
    target,
    [
      [x0, y0, z1],
      [x0, y0, z0],
      [x0, y1, z0],
      [x0, y1, z1],
    ],
    sideColor,
  );
  pushColoredQuad(
    target,
    [
      [x1, y0, z0],
      [x1, y0, z1],
      [x1, y1, z1],
      [x1, y1, z0],
    ],
    sideColor,
  );
}

/** Builds emissive panels and dark mounting stems for ceiling lights. */
export function createIndustrialLightGeometry(
  fixtures: readonly IndustrialLightFixture[],
  ceilingHeight: number = DEFAULT_ARENA.height,
): Float32Array {
  const vertices: number[] = [];
  const housing: Color = [0.055, 0.065, 0.075];
  const emitter: Color = [1.0, 0.88, 0.62];
  for (const fixture of fixtures) {
    pushLightBox(vertices, fixture.position, fixture.size, housing, emitter);
    const stemHeight = Math.max(0.1, ceilingHeight - fixture.position[1]);
    pushLightBox(
      vertices,
      [
        fixture.position[0],
        fixture.position[1] + fixture.size[1] / 2 + stemHeight / 2,
        fixture.position[2],
      ],
      [0.12, stemHeight, 0.12],
      housing,
      housing,
    );
  }
  return new Float32Array(vertices);
}
