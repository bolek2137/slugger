import { describe, expect, it } from 'vitest';
import { ARENA_OBSTACLES, OBSTACLE_HEIGHT_M } from '../game/contract';
import {
  createObstacleEdges,
  createObstacleGeometry,
  OBSTACLE_VERTEX_FLOATS,
} from './obstacles';

describe('arena cover obstacles', () => {
  it('defines three 2.7 m tall rectangular boxes', () => {
    expect(OBSTACLE_HEIGHT_M).toBeCloseTo(2.7, 6);
    expect(ARENA_OBSTACLES).toHaveLength(3);
    for (const obstacle of ARENA_OBSTACLES) {
      expect(obstacle.min.y).toBe(0);
      expect(obstacle.max.y).toBeCloseTo(OBSTACLE_HEIGHT_M, 6);
      expect(obstacle.max.x).toBeGreaterThan(obstacle.min.x);
      expect(obstacle.max.z).toBeGreaterThan(obstacle.min.z);
    }
  });

  it('matches the authoritative server obstacle definitions', () => {
    expect(ARENA_OBSTACLES).toEqual([
      {
        min: { x: -11, y: 0, z: -2 },
        max: { x: -8, y: 2.7, z: 2 },
      },
      {
        min: { x: 8, y: 0, z: -2 },
        max: { x: 11, y: 2.7, z: 2 },
      },
      {
        min: { x: -2, y: 0, z: 9 },
        max: { x: 2, y: 2.7, z: 12 },
      },
    ]);
  });

  it('builds six textured faces per box with unit normals', () => {
    const vertices = createObstacleGeometry();
    expect(vertices.length).toBe(3 * 36 * OBSTACLE_VERTEX_FLOATS);
    for (
      let offset = 0;
      offset < vertices.length;
      offset += OBSTACLE_VERTEX_FLOATS
    ) {
      const nx = vertices[offset + 3];
      const ny = vertices[offset + 4];
      const nz = vertices[offset + 5];
      expect(Math.hypot(nx, ny, nz)).toBeCloseTo(1, 6);
      expect(vertices[offset + 1]).toBeGreaterThanOrEqual(0);
      expect(vertices[offset + 1]).toBeLessThanOrEqual(
        OBSTACLE_HEIGHT_M + 1.0e-5,
      );
    }
  });

  it('builds 12 outline edges per box', () => {
    const edges = createObstacleEdges();
    expect(edges.length).toBe(3 * 12 * 2 * 3);
    for (let index = 0; index < edges.length; index += 3) {
      expect(Number.isFinite(edges[index])).toBe(true);
      expect(Number.isFinite(edges[index + 1])).toBe(true);
      expect(Number.isFinite(edges[index + 2])).toBe(true);
    }
  });
});
