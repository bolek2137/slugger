import { describe, expect, it } from 'vitest';
import type { RenderPlayer } from '../game/contract';
import {
  ARENA_VERTEX_FLOATS,
  createArenaGeometry,
  createArenaGrid,
  createIndustrialLightGeometry,
  createSphereGeometry,
  GRID_VERTEX_FLOATS,
  industrialLightFixtures,
  LIGHT_VERTEX_FLOATS,
  PLAYER_INSTANCE_FLOATS,
  SPHERE_VERTEX_FLOATS,
  sphereVertexCount,
  writePlayerInstances,
} from './geometry';

describe('arena geometry', () => {
  it('creates one floor and four walls inside the configured bounds', () => {
    const data = createArenaGeometry();
    expect(data.length % ARENA_VERTEX_FLOATS).toBe(0);
    expect(data.length / ARENA_VERTEX_FLOATS).toBe(30);
    const materials = new Set<number>();
    for (let offset = 0; offset < data.length; offset += ARENA_VERTEX_FLOATS) {
      const x = data[offset];
      const y = data[offset + 1];
      const z = data[offset + 2];
      const nx = data[offset + 3];
      const ny = data[offset + 4];
      const nz = data[offset + 5];
      const material = data[offset + 8];
      expect(Math.abs(x)).toBeLessThanOrEqual(24);
      expect(Math.abs(z)).toBeLessThanOrEqual(24);
      expect(y).toBeGreaterThanOrEqual(0);
      expect(y).toBeLessThanOrEqual(45);
      expect(Math.hypot(nx, ny, nz)).toBeCloseTo(1, 6);
      expect(data[offset + 6]).toBeGreaterThanOrEqual(0);
      expect(data[offset + 7]).toBeGreaterThanOrEqual(0);
      materials.add(material);
    }
    expect(materials).toEqual(new Set([0, 1]));
  });

  it('creates a bounded line grid', () => {
    const grid = createArenaGrid();
    expect(grid.length % GRID_VERTEX_FLOATS).toBe(0);
    expect(grid.length).toBeGreaterThan(0);
  });

  it('creates five ceiling fixtures with emissive panel geometry', () => {
    const fixtures = industrialLightFixtures();
    expect(fixtures).toHaveLength(5);
    for (const fixture of fixtures) {
      expect(fixture.position[1]).toBeLessThan(45);
      expect(fixture.position[1]).toBeGreaterThan(40);
    }
    const data = createIndustrialLightGeometry(fixtures);
    expect(data.length % LIGHT_VERTEX_FLOATS).toBe(0);
    expect(data.length / LIGHT_VERTEX_FLOATS).toBeGreaterThan(0);
  });
});

describe('sphere geometry', () => {
  it('uses unit sphere positions as normals', () => {
    const data = createSphereGeometry(12, 8);
    expect(data.length / SPHERE_VERTEX_FLOATS).toBe(sphereVertexCount(12, 8));
    for (let offset = 0; offset < data.length; offset += SPHERE_VERTEX_FLOATS) {
      const x = data[offset];
      const y = data[offset + 1];
      const z = data[offset + 2];
      expect(Math.hypot(x, y, z)).toBeCloseTo(1, 5);
      expect(data[offset + 3]).toBeCloseTo(x, 6);
      expect(data[offset + 4]).toBeCloseTo(y, 6);
      expect(data[offset + 5]).toBeCloseTo(z, 6);
    }
  });

  it('writes reusable player instance data with stable colors', () => {
    const players: RenderPlayer[] = [
      {
        playerId: 1,
        position: { x: 1, y: 2, z: 3 },
        velocity: { x: 0, y: 0, z: 0 },
        color: [0.1, 0.2, 0.3],
        isLocal: true,
        animationState: 'idle',
        aimYaw: 0,
      },
      {
        playerId: 2,
        position: { x: -1, y: 3, z: -2 },
        velocity: { x: 0, y: 0, z: 0 },
        color: [0.4, 0.5, 0.6],
        isLocal: false,
        animationState: 'idle',
        aimYaw: 0,
      },
    ];
    const target = new Float32Array(PLAYER_INSTANCE_FLOATS * 2);
    expect(writePlayerInstances(target, players)).toBe(2);
    const first = Array.from(target.slice(0, 6));
    expect(first[0]).toBeCloseTo(1, 6);
    expect(first[1]).toBeCloseTo(2, 6);
    expect(first[2]).toBeCloseTo(3, 6);
    expect(first[3]).toBeCloseTo(0.1, 6);
    expect(first[4]).toBeCloseTo(0.2, 6);
    expect(first[5]).toBeCloseTo(0.3, 6);
    const second = Array.from(target.slice(6, 12));
    expect(second[0]).toBeCloseTo(-1, 6);
    expect(second[1]).toBeCloseTo(3, 6);
    expect(second[2]).toBeCloseTo(-2, 6);
    expect(second[3]).toBeCloseTo(0.4, 6);
    expect(second[4]).toBeCloseTo(0.5, 6);
    expect(second[5]).toBeCloseTo(0.6, 6);
  });
});
