/** Dark-green metal cover obstacles rendered as part of the arena. */

import type { DrawCommand, Regl } from 'regl';
import { ARENA_OBSTACLES } from '../game/contract';
import type { Vec3 } from '../game/contract';
import { createDarkGreenPixels, MATERIAL_TEXTURE_SIZE } from './materials';

export const OBSTACLE_VERTEX_FLOATS = 9;

type ReglBuffer = ReturnType<Regl['buffer']>;
type ReglTexture = ReturnType<Regl['texture']>;

const VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec2 aUV;
uniform mat4 uViewProjection;
out vec3 vNormal;
out vec3 vWorldPosition;
out vec2 vUV;
void main() {
  vNormal = aNormal;
  vWorldPosition = aPosition;
  vUV = aUV;
  gl_Position = uViewProjection * vec4(aPosition, 1.0);
}
`;

const FRAGMENT_SHADER = `#version 300 es
precision highp float;
in vec3 vNormal;
in vec3 vWorldPosition;
in vec2 vUV;
uniform sampler2D uCover;
uniform vec3 uLightDirection;
uniform vec3 uCameraPosition;
out vec4 outColor;
void main() {
  vec3 base = texture(uCover, vUV).rgb;
  vec3 normal = normalize(vNormal);
  vec3 lightDirection = normalize(-uLightDirection);
  float diffuse = max(dot(normal, lightDirection), 0.0);
  vec3 viewDirection = normalize(uCameraPosition - vWorldPosition);
  vec3 halfway = normalize(lightDirection + viewDirection);
  float specular = pow(max(dot(normal, halfway), 0.0), 60.0);
  vec3 color = base * (0.32 + 0.62 * diffuse) + vec3(0.45, 0.65, 0.5) * specular * 0.35;
  outColor = vec4(color, 1.0);
}
`;

const EDGE_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 aPosition;
uniform mat4 uViewProjection;
void main() {
  gl_Position = uViewProjection * vec4(aPosition, 1.0);
}
`;

const EDGE_FRAGMENT_SHADER = `#version 300 es
precision highp float;
uniform vec3 uColor;
out vec4 outColor;
void main() {
  outColor = vec4(uColor, 1.0);
}
`;

function pushVertex(
  vertices: number[],
  position: readonly [number, number, number],
  normal: readonly [number, number, number],
  uv: readonly [number, number],
): void {
  vertices.push(
    position[0],
    position[1],
    position[2],
    normal[0],
    normal[1],
    normal[2],
    uv[0],
    uv[1],
    1,
  );
}

function pushFace(
  vertices: number[],
  corners: readonly (readonly [number, number, number])[],
  normal: readonly [number, number, number],
): void {
  const order = [0, 1, 2, 0, 2, 3];
  const uvs: readonly (readonly [number, number])[] = [
    [0, 0],
    [1, 0],
    [1, 1],
    [0, 1],
  ];
  for (const index of order) {
    pushVertex(vertices, corners[index], normal, uvs[index]);
  }
}

/** Builds all obstacle boxes as position/normal/UV/material vertices. */
export function createObstacleGeometry(
  obstacles: readonly { min: Vec3; max: Vec3 }[] = ARENA_OBSTACLES,
): Float32Array {
  const vertices: number[] = [];
  for (const obstacle of obstacles) {
    const { min, max } = obstacle;
    pushFace(
      vertices,
      [
        [max.x, min.y, max.z],
        [max.x, max.y, max.z],
        [max.x, max.y, min.z],
        [max.x, min.y, min.z],
      ],
      [1, 0, 0],
    );
    pushFace(
      vertices,
      [
        [min.x, min.y, min.z],
        [min.x, max.y, min.z],
        [min.x, max.y, max.z],
        [min.x, min.y, max.z],
      ],
      [-1, 0, 0],
    );
    pushFace(
      vertices,
      [
        [min.x, max.y, min.z],
        [min.x, max.y, max.z],
        [max.x, max.y, max.z],
        [max.x, max.y, min.z],
      ],
      [0, 1, 0],
    );
    pushFace(
      vertices,
      [
        [min.x, min.y, max.z],
        [min.x, min.y, min.z],
        [max.x, min.y, min.z],
        [max.x, min.y, max.z],
      ],
      [0, -1, 0],
    );
    pushFace(
      vertices,
      [
        [min.x, min.y, max.z],
        [max.x, min.y, max.z],
        [max.x, max.y, max.z],
        [min.x, max.y, max.z],
      ],
      [0, 0, 1],
    );
    pushFace(
      vertices,
      [
        [max.x, min.y, min.z],
        [min.x, min.y, min.z],
        [min.x, max.y, min.z],
        [max.x, max.y, min.z],
      ],
      [0, 0, -1],
    );
  }
  return new Float32Array(vertices);
}

/** Builds 12 outline edges per box (24 vertices per box). */
export function createObstacleEdges(
  obstacles: readonly { min: Vec3; max: Vec3 }[] = ARENA_OBSTACLES,
): Float32Array {
  const vertices: number[] = [];
  const edges = [
    [0, 1],
    [1, 2],
    [2, 3],
    [3, 0],
    [4, 5],
    [5, 6],
    [6, 7],
    [7, 4],
    [0, 4],
    [1, 5],
    [2, 6],
    [3, 7],
  ];
  for (const obstacle of obstacles) {
    const min = {
      x: obstacle.min.x - 0.01,
      y: obstacle.min.y - 0.01,
      z: obstacle.min.z - 0.01,
    };
    const max = {
      x: obstacle.max.x + 0.01,
      y: obstacle.max.y + 0.01,
      z: obstacle.max.z + 0.01,
    };
    const corners: readonly (readonly [number, number, number])[] = [
      [min.x, min.y, min.z],
      [max.x, min.y, min.z],
      [max.x, min.y, max.z],
      [min.x, min.y, max.z],
      [min.x, max.y, min.z],
      [max.x, max.y, min.z],
      [max.x, max.y, max.z],
      [min.x, max.y, max.z],
    ];
    for (const [from, to] of edges) {
      vertices.push(...corners[from], ...corners[to]);
    }
  }
  return new Float32Array(vertices);
}

export interface ObstacleRenderer {
  render(viewProjection: Float32Array, cameraPosition: Vec3): void;
  getDrawCalls(): number;
  destroy(): void;
}

interface ObstacleDrawProps {
  viewProjection: Float32Array;
  cameraPosition: [number, number, number];
}

export function createObstacleRenderer(regl: Regl): ObstacleRenderer {
  const buffer: ReglBuffer = regl.buffer({
    data: createObstacleGeometry(),
    usage: 'static',
  });
  const edgeBuffer: ReglBuffer = regl.buffer({
    data: createObstacleEdges(),
    usage: 'static',
  });
  const texture: ReglTexture = regl.texture({
    data: createDarkGreenPixels(),
    width: MATERIAL_TEXTURE_SIZE,
    height: MATERIAL_TEXTURE_SIZE,
    mag: 'linear',
    min: 'linear mipmap linear',
    wrap: 'repeat',
    mipmap: true,
  });

  const draw: DrawCommand = regl({
    vert: VERTEX_SHADER,
    frag: FRAGMENT_SHADER,
    attributes: {
      aPosition: { buffer, stride: OBSTACLE_VERTEX_FLOATS * 4, offset: 0 },
      aNormal: { buffer, stride: OBSTACLE_VERTEX_FLOATS * 4, offset: 3 * 4 },
      aUV: { buffer, stride: OBSTACLE_VERTEX_FLOATS * 4, offset: 6 * 4 },
    },
    uniforms: {
      uViewProjection: regl.prop<ObstacleDrawProps, 'viewProjection'>(
        'viewProjection',
      ),
      uCameraPosition: regl.prop<ObstacleDrawProps, 'cameraPosition'>(
        'cameraPosition',
      ),
      uCover: texture,
      uLightDirection: [-0.35, -1, -0.25],
    },
    count: ARENA_OBSTACLES.length * 36,
    primitive: 'triangles',
    depth: { enable: true },
  });

  const drawEdges: DrawCommand = regl({
    vert: EDGE_VERTEX_SHADER,
    frag: EDGE_FRAGMENT_SHADER,
    attributes: {
      aPosition: { buffer: edgeBuffer, size: 3 },
    },
    uniforms: {
      uViewProjection: regl.prop<
        { viewProjection: Float32Array },
        'viewProjection'
      >('viewProjection'),
      uColor: [0.02, 0.08, 0.04],
    },
    count: ARENA_OBSTACLES.length * 24,
    primitive: 'lines',
    depth: { enable: true },
  });

  return {
    render(viewProjection, cameraPosition) {
      draw({
        viewProjection,
        cameraPosition: [cameraPosition.x, cameraPosition.y, cameraPosition.z],
      });
      drawEdges({ viewProjection });
    },
    getDrawCalls() {
      return 2;
    },
    destroy() {
      buffer.destroy();
      edgeBuffer.destroy();
      texture.destroy();
    },
  };
}
