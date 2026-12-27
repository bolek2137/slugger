import createREGL, { type DrawCommand, type Regl } from 'regl';
import { DEFAULT_ARENA } from '../game/contract';
import type {
  ArenaConfig,
  RenderFrame,
  RendererDiagnostics,
  WeaponId,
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
uniform float uAnimState; // 0=idle, 1=walking, 2=jumping, 3=falling, 4=landing, 5=dead, 6=sleeping
uniform float uAnimTime;  // seconds, for bobbing/walking cycle
uniform vec3 uAnimScale;  // per-axis scale for stretch/squash effects
out vec3 vNormal;
out vec3 vColor;
void main() {
  // Apply per-axis animation scale (stretch/squash).
  vec3 scaled = aPosition * uAnimScale;
  // Walking bob: offset Y by sin wave.
  if (uAnimState == 1.0) {
    scaled.y += sin(uAnimTime * 10.0) * 0.08;
  }
  vec3 world = (scaled * uRadius) + uPosition;
  gl_Position = uViewProjection * vec4(world, 1.0);
  vNormal = aNormal * uAnimScale;
  vColor = uColor;
}
`;

const BEAM_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 aPosition;
uniform mat4 uViewProjection;
uniform vec3 uColor;
out vec3 vColor;
void main() {
  gl_Position = uViewProjection * vec4(aPosition, 1.0);
  vColor = uColor;
}
`;

const BEAM_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in vec3 vColor;
out vec4 outColor;
void main() {
  outColor = vec4(vColor, 1.0);
}
`;

const HIT_EFFECT_VERTEX_SHADER = `#version 300 es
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
  animState: number;
  animTime: number;
  animScale: [number, number, number];
}

/** Transient railgun beam drawn from shooter to confirmed hit point. */
interface ActiveBeam {
  start: [number, number, number];
  end: [number, number, number];
  endTime: number;
}

/** Transient nailgun projectile simulated client-side for cosmetic feedback. */
interface ActiveProjectile {
  position: [number, number, number];
  velocity: [number, number, number];
  weaponId: WeaponId;
  endTime: number;
}

/** Transient hit-effect flash at a confirmed impact point. */
interface ActiveHitEffect {
  position: [number, number, number];
  type: 'kill' | 'wound';
  endTime: number;
}

/** Railgun beam colour. */
const BEAM_COLOR: [number, number, number] = [1.0, 0.6, 0.1];

/** Nailgun projectile colours by weapon. */
const PROJECTILE_COLOR: Record<WeaponId, [number, number, number]> = {
  railgun: [1.0, 0.6, 0.1],
  nailgun: [1.0, 0.9, 0.3],
};

/** Hit-effect colours by severity. */
const HIT_EFFECT_COLOR: Record<'kill' | 'wound', [number, number, number]> = {
  kill: [1.0, 0.2, 0.2],
  wound: [1.0, 0.9, 0.3],
};

function createPlayerDraw(regl: Regl, sphereBuffer: ReglBuffer): DrawCommand {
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
      uAnimState: regl.prop<PlayerDrawProps, 'animState'>('animState'),
      uAnimTime: regl.prop<PlayerDrawProps, 'animTime'>('animTime'),
      uAnimScale: regl.prop<PlayerDrawProps, 'animScale'>('animScale'),
    },
    count: sphereVertexCount(),
    primitive: 'triangles',
    depth: { enable: true },
  });
}

/** Creates the full Phase 1 arena renderer with Phase 2 combat effects. */
export function createGameRenderer(
  canvas: HTMLCanvasElement,
  arena: Readonly<ArenaConfig> = DEFAULT_ARENA,
) {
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

    // Combat cosmetic effects (railgun beams, nailgun projectiles, hit flashes).
    // These are client-side predictions only; the server decides outcomes.
    const beamBuffer = regl.buffer({ usage: 'dynamic' });
    const drawBeam: DrawCommand = regl({
      vert: BEAM_VERTEX_SHADER,
      frag: BEAM_FRAGMENT_SHADER,
      attributes: {
        aPosition: {
          buffer: beamBuffer,
          stride: 0,
          offset: 0,
        },
      },
      uniforms: {
        uViewProjection: regl.prop<ViewProjectionProps, 'viewProjection'>(
          'viewProjection',
        ),
        uColor: regl.prop<{ uColor: [number, number, number] }, 'uColor'>(
          'uColor',
        ),
      },
      count: 0,
      primitive: 'lines',
      depth: { enable: false },
    });

    const drawHitEffect: DrawCommand = regl({
      vert: HIT_EFFECT_VERTEX_SHADER,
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
        uPosition: regl.prop<
          { position: [number, number, number] },
          'position'
        >('position'),
        uColor: regl.prop<{ color: [number, number, number] }, 'color'>(
          'color',
        ),
        uLightDirection: LIGHT_DIRECTION,
        uRadius: regl.prop<{ radius: number }, 'radius'>('radius'),
      },
      count: sphereVertexCount(),
      primitive: 'triangles',
      depth: { enable: true },
    });

    const activeBeams: ActiveBeam[] = [];
    const activeProjectiles: ActiveProjectile[] = [];
    const activeHitEffects: ActiveHitEffect[] = [];

    const now = (): number => performance.now();

    let drawCalls = 0;

    /** Draws all active combat effects and removes expired ones. */
    function drawCombatEffects(
      viewProjection: Float32Array,
      time: number,
    ): void {
      // --- Railgun beams (lines) ---
      let beamVertexCount = 0;
      const beamVertices: number[] = [];
      const liveBeams: ActiveBeam[] = [];
      for (const beam of activeBeams) {
        if (time >= beam.endTime) {
          continue;
        }
        liveBeams.push(beam);
        beamVertices.push(...beam.start, ...beam.end);
        beamVertexCount += 2;
      }
      activeBeams.length = 0;
      activeBeams.push(...liveBeams);

      if (beamVertexCount > 0) {
        beamBuffer({ data: new Float32Array(beamVertices) });
        drawBeam({
          viewProjection,
          uColor: BEAM_COLOR,
          count: beamVertexCount,
        });
        drawCalls += 1;
      }

      // --- Nailgun projectiles (spheres) ---
      const liveProjectiles: ActiveProjectile[] = [];
      for (const projectile of activeProjectiles) {
        if (time >= projectile.endTime) {
          continue;
        }
        // Simple linear cosmetic movement; server authoritative.
        projectile.position[0] += projectile.velocity[0] * 0.016;
        projectile.position[1] += projectile.velocity[1] * 0.016;
        projectile.position[2] += projectile.velocity[2] * 0.016;
        liveProjectiles.push(projectile);
      }
      activeProjectiles.length = 0;
      activeProjectiles.push(...liveProjectiles);

      for (const projectile of activeProjectiles) {
        drawHitEffect({
          viewProjection,
          position: projectile.position,
          color: PROJECTILE_COLOR[projectile.weaponId],
          radius: 0.12,
        });
        drawCalls += 1;
      }

      // --- Hit-effect flashes (spheres) ---
      const liveHitEffects: ActiveHitEffect[] = [];
      for (const effect of activeHitEffects) {
        if (time >= effect.endTime) {
          continue;
        }
        liveHitEffects.push(effect);
      }
      activeHitEffects.length = 0;
      activeHitEffects.push(...liveHitEffects);

      const flashRadius = 0.35;
      for (const effect of activeHitEffects) {
        const pulse = Math.sin((effect.endTime - time) * 0.02) * 0.5 + 0.5;
        const radius = flashRadius * (0.5 + 0.5 * pulse);
        drawHitEffect({
          viewProjection,
          position: effect.position,
          color: HIT_EFFECT_COLOR[effect.type],
          radius,
        });
        drawCalls += 1;
      }
    }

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
        drawCalls = 2;
        const animStateMap: Record<string, number> = {
          idle: 0,
          walking: 1,
          jumping: 2,
          falling: 3,
          landing: 4,
          dead: 5,
          sleeping: 6,
        };
        const animTimeSeconds = now() / 1000; // seconds for animation cycle
        for (const player of frame.players) {
          const animState = animStateMap[player.animationState] ?? 0;
          // Animation scale per state: stretch vertically for jumping/falling,
          // squash for landing/dead, normal for idle/walking/sleeping.
          let animScale: [number, number, number] = [1, 1, 1];
          if (
            player.animationState === 'jumping' ||
            player.animationState === 'falling'
          ) {
            animScale = [0.85, 1.25, 0.85];
          } else if (player.animationState === 'landing') {
            animScale = [1.15, 0.7, 1.15];
          } else if (player.animationState === 'dead') {
            animScale = [1.3, 0.4, 1.3];
          }
          // Sleeping players are drawn slightly smaller and at rest.
          if (player.animationState === 'sleeping') {
            animScale = [0.9, 0.9, 0.9];
          }
          drawPlayer({
            viewProjection,
            position: [player.position.x, player.position.y, player.position.z],
            color: player.color,
            radius: arena.playerRadius,
            animState,
            animTime: animTimeSeconds,
            animScale,
          });
          drawCalls += 1;
        }

        diagnostics.drawCalls = drawCalls;
        diagnostics.playerInstances = frame.players.length;
        diagnostics.frameCpuMs = performance.now() - startedAt;

        // Draw and age combat cosmetic effects.
        const t = now();
        drawCombatEffects(viewProjection, t);
      },
      /** Spawn a client-predicted railgun beam (cosmetic only). */
      spawnBeam(
        start: [number, number, number],
        end: [number, number, number],
        durationMs: number,
      ): void {
        activeBeams.push({ start, end, endTime: now() + durationMs });
      },
      /** Spawn a client-predicted nailgun projectile (cosmetic only). */
      spawnProjectile(
        position: [number, number, number],
        velocity: [number, number, number],
        weaponId: WeaponId,
        lifeMs: number,
      ): void {
        activeProjectiles.push({
          position: [...position],
          velocity: [...velocity],
          weaponId,
          endTime: now() + lifeMs,
        });
      },
      /** Spawn a client-predicted hit-effect flash (cosmetic only). */
      spawnHitEffect(
        position: [number, number, number],
        type: 'kill' | 'wound',
        durationMs: number,
      ): void {
        activeHitEffects.push({
          position: [...position],
          type,
          endTime: now() + durationMs,
        });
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
        beamBuffer.destroy();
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
