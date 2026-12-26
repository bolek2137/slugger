import createREGL, { type DrawCommand, type Regl } from 'regl';
import { DEFAULT_ARENA } from '../game/contract';
import type {
  ArenaConfig,
  GameRenderer,
  RenderFrame,
  RendererDiagnostics,
} from '../game/contract';
import { mat4LookAt, mat4Multiply, mat4Perspective } from './math';
import {
  ARENA_VERTEX_FLOATS,
  createArenaGeometry,
  createArenaGrid,
  createSphereGeometry,
  GRID_VERTEX_FLOATS,
  SPHERE_VERTEX_FLOATS,
  sphereVertexCount,
} from './geometry';
import { createWebGL2Context, WEBGL2_CONTEXT_ATTRIBUTES } from './context';
import { CLEAR_COLOR, formatInitError } from './scene';

const STATIC_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec3 aColor;
uniform mat4 uViewProjection;
out vec3 vNormal;
out vec3 vColor;
void main() {
  gl_Position = uViewProjection * vec4(aPosition, 1.0);
  vNormal = aNormal;
  vColor = aColor;
}
`;

const STATIC_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in vec3 vNormal;
in vec3 vColor;
uniform vec3 uLightDirection;
out vec4 outColor;
void main() {
  float diffuse = max(dot(normalize(vNormal), normalize(-uLightDirection)), 0.0);
  outColor = vec4(vColor * (0.38 + 0.62 * diffuse), 1.0);
}
`;

const GRID_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aColor;
uniform mat4 uViewProjection;
out vec3 vColor;
void main() {
  gl_Position = uViewProjection * vec4(aPosition, 1.0);
  vColor = aColor;
}
`;

const GRID_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in vec3 vColor;
out vec4 outColor;
void main() {
  outColor = vec4(vColor, 1.0);
}
`;

const SPHERE_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aNormal;
uniform mat4 uViewProjection;
uniform vec3 uPosition;
uniform vec3 uColor;
uniform float uRadius;
out vec3 vNormal;
out vec3 vColor;
void main() {
  vec3 world = (aPosition * uRadius) + uPosition;
  gl_Position = uViewProjection * vec4(world, 1.0);
  vNormal = aNormal;
  vColor = uColor;
}
`;

const LIGHT_DIRECTION: [number, number, number] = [-0.35, -1, -0.25];

type ReglBuffer = ReturnType<Regl['buffer']>;

interface ViewProjectionProps {
  viewProjection: Float32Array;
}

interface PlayerDrawProps extends ViewProjectionProps {
  position: [number, number, number];
  color: [number, number, number];
  radius: number;
}

function createPlayerDraw(
  regl: Regl,
  sphereBuffer: ReglBuffer,
): DrawCommand {
  return regl({
    vert: SPHERE_VERTEX_SHADER,
    frag: STATIC_FRAGMENT_SHADER,
    attributes: {
      aPosition: {
        buffer: sphereBuffer,
        stride: SPHERE_VERTEX_FLOATS * 4,
        offset: 0,
      },
      aNormal: {
        buffer: sphereBuffer,
        stride: SPHERE_VERTEX_FLOATS * 4,
        offset: 3 * 4,
      },
    },
    uniforms: {
      uViewProjection: regl.prop<ViewProjectionProps, 'viewProjection'>(
        'viewProjection',
      ),
      uPosition: regl.prop<PlayerDrawProps, 'position'>('position'),
      uColor: regl.prop<PlayerDrawProps, 'color'>('color'),
      uLightDirection: LIGHT_DIRECTION,
      uRadius: regl.prop<PlayerDrawProps, 'radius'>('radius'),
    },
    count: sphereVertexCount(),
    primitive: 'triangles',
    depth: { enable: true },
  });
}

/** Creates the full Phase 1 arena renderer. */
export function createGameRenderer(
  canvas: HTMLCanvasElement,
  arena: Readonly<ArenaConfig> = DEFAULT_ARENA,
): GameRenderer {
  const gl = createWebGL2Context(canvas);
  let regl: Regl;
  try {
    regl = createREGL({
      gl: gl as unknown as WebGLRenderingContext,
      attributes: WEBGL2_CONTEXT_ATTRIBUTES,
    });
  } catch (error) {
    throw new Error(
      `regl could not wrap the WebGL 2 context: ${formatInitError(error)}`,
      { cause: error },
    );
  }

  try {
    const arenaData = createArenaGeometry(arena);
    const gridData = createArenaGrid(arena);
    const sphereData = createSphereGeometry();
    const staticBuffer = regl.buffer({
      data: arenaData,
      usage: 'static',
    });
    const gridBuffer = regl.buffer({
      data: gridData,
      usage: 'static',
    });
    const sphereBuffer = regl.buffer({
      data: sphereData,
      usage: 'static',
    });

    const drawArena: DrawCommand = regl({
      vert: STATIC_VERTEX_SHADER,
      frag: STATIC_FRAGMENT_SHADER,
      attributes: {
        aPosition: {
          buffer: staticBuffer,
          stride: ARENA_VERTEX_FLOATS * 4,
          offset: 0,
        },
        aNormal: {
          buffer: staticBuffer,
          stride: ARENA_VERTEX_FLOATS * 4,
          offset: 3 * 4,
        },
        aColor: {
          buffer: staticBuffer,
          stride: ARENA_VERTEX_FLOATS * 4,
          offset: 6 * 4,
        },
      },
      uniforms: {
        uViewProjection: regl.prop<ViewProjectionProps, 'viewProjection'>(
          'viewProjection',
        ),
        uLightDirection: LIGHT_DIRECTION,
      },
      count: arenaData.length / ARENA_VERTEX_FLOATS,
      primitive: 'triangles',
      depth: { enable: true },
    });

    const gridVertices = gridData.length / GRID_VERTEX_FLOATS;
    const drawGrid: DrawCommand = regl({
      vert: GRID_VERTEX_SHADER,
      frag: GRID_FRAGMENT_SHADER,
      attributes: {
        aPosition: {
          buffer: gridBuffer,
          stride: GRID_VERTEX_FLOATS * 4,
          offset: 0,
        },
        aColor: {
          buffer: gridBuffer,
          stride: GRID_VERTEX_FLOATS * 4,
          offset: 3 * 4,
        },
      },
      uniforms: {
        uViewProjection: regl.prop<ViewProjectionProps, 'viewProjection'>(
          'viewProjection',
        ),
      },
      count: gridVertices,
      primitive: 'lines',
      depth: { enable: true },
    });

    const drawPlayer = createPlayerDraw(regl, sphereBuffer);
    const projection = new Float32Array(16);
    const view = new Float32Array(16);
    const viewProjection = new Float32Array(16);
    const viewProjectionProps = { viewProjection };
    const diagnostics: RendererDiagnostics = {
      drawCalls: 0,
      playerInstances: 0,
      frameCpuMs: 0,
    };
    let destroyed = false;
    let width = 0;
    let height = 0;

    const resize = (): void => {
      const pixelRatio = Math.min(window.devicePixelRatio || 1, 2);
      const cssWidth = Math.max(1, canvas.clientWidth || canvas.width);
      const cssHeight = Math.max(1, canvas.clientHeight || canvas.height);
      const nextWidth = Math.max(1, Math.floor(cssWidth * pixelRatio));
      const nextHeight = Math.max(1, Math.floor(cssHeight * pixelRatio));
      if (nextWidth === width && nextHeight === height) {
        return;
      }
      width = nextWidth;
      height = nextHeight;
      canvas.width = width;
      canvas.height = height;
      gl.viewport(0, 0, width, height);
    };

    return {
      render(frame: RenderFrame): void {
        if (destroyed) {
          return;
        }
        const startedAt = performance.now();
        resize();

        const aspect = width > 0 && height > 0 ? width / height : 1;
        mat4Perspective(
          projection,
          frame.camera.fovYRadians,
          aspect,
          0.05,
          200,
        );
        const cosPitch = Math.cos(frame.camera.pitch);
        const forwardX = Math.sin(frame.camera.yaw) * cosPitch;
        const forwardY = Math.sin(frame.camera.pitch);
        const forwardZ = -Math.cos(frame.camera.yaw) * cosPitch;
        mat4LookAt(
          view,
          frame.camera.position.x,
          frame.camera.position.y,
          frame.camera.position.z,
          frame.camera.position.x + forwardX,
          frame.camera.position.y + forwardY,
          frame.camera.position.z + forwardZ,
          0,
          1,
          0,
        );
        mat4Multiply(viewProjection, projection, view);

        regl.clear({ color: CLEAR_COLOR, depth: 1 });
        drawArena(viewProjectionProps);
        drawGrid(viewProjectionProps);
        let drawCalls = 2;
        for (const player of frame.players) {
          drawPlayer({
            viewProjection,
            position: [
              player.position.x,
              player.position.y,
              player.position.z,
            ],
            color: player.color,
            radius: arena.playerRadius,
          });
          drawCalls += 1;
        }

        diagnostics.drawCalls = drawCalls;
        diagnostics.playerInstances = frame.players.length;
        diagnostics.frameCpuMs = performance.now() - startedAt;
      },
      resize,
      diagnostics(): RendererDiagnostics {
        return diagnostics;
      },
      destroy(): void {
        if (destroyed) {
          return;
        }
        destroyed = true;
        staticBuffer.destroy();
        gridBuffer.destroy();
        sphereBuffer.destroy();
        regl.destroy();
      },
    };
  } catch (error) {
    regl.destroy();
    throw new Error(
      `regl could not create the arena renderer: ${formatInitError(error)}`,
      { cause: error },
    );
  }
}
