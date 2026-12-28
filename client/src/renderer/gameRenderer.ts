import createREGL, { type DrawCommand, type Regl } from 'regl';
import { DEFAULT_ARENA } from '../game/contract';
import type {
  ArenaConfig,
  RenderFrame,
  RendererDiagnostics,
  Vec3,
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
import { HumanoidRenderer } from './humanoid';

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

const BEAM_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 aPosition;
uniform mat4 uViewProjection;
uniform vec3 uColor;
uniform float uAlpha;
out vec3 vColor;
out float vAlpha;
void main() {
  gl_Position = uViewProjection * vec4(aPosition, 1.0);
  vColor = uColor;
  vAlpha = uAlpha;
}
`;

const BEAM_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in vec3 vColor;
in float vAlpha;
out vec4 outColor;
void main() {
  outColor = vec4(vColor, vAlpha);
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

interface ViewProjectionProps {
  viewProjection: Float32Array;
}

/** Number of vertices in the four-sided beam tube (4 sides × 2 triangles × 3 vertices). */
const BEAM_VERTEX_COUNT = 24;

/** Transient railgun beam drawn from shooter to confirmed hit point. */
interface ActiveBeam {
  start: [number, number, number];
  end: [number, number, number];
  startTime: number;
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

// SPHERE_VERTEX_SHADER and PLAYER_DRAW_PROPS are no longer used by the
// humanoid renderer but kept for reference if needed in future.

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
    const staticBuffer = regl.buffer({
      data: arenaData,
      usage: 'static',
    });
    const gridBuffer = regl.buffer({
      data: gridData,
      usage: 'static',
    });
    // Sphere buffer retained for hit-effect flashes (cosmetic only).
    const sphereData = createSphereGeometry();
    const sphereBuffer = regl.buffer({
      data: sphereData,
      usage: 'static',
    });
    const humanoidRenderer = new HumanoidRenderer(regl);

    /** Dev-only: toggle hitbox visualization via toggleHitboxes(). */
    let showHitboxes = false;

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

    // HumanoidRenderer handles all player rendering (head, torso, arms, legs).

    // Combat cosmetic effects (railgun beams, nailgun projectiles, hit flashes).
    // These are client-side predictions only; the server decides outcomes.
    // Preallocate the exact tube size once and update it with subdata. Creating a
    // zero-length buffer and later replacing its data leaves regl's cached
    // vertex-array state stale, which made confirmed beams invisible.
    const beamBuffer = regl.buffer({
      data: new Float32Array(BEAM_VERTEX_COUNT * 3),
      usage: 'dynamic',
    });
    const drawBeam: DrawCommand = regl({
      vert: BEAM_VERTEX_SHADER,
      frag: BEAM_FRAGMENT_SHADER,
      attributes: {
        aPosition: {
          buffer: beamBuffer,
          size: 3,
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
        uAlpha: regl.prop<{ uAlpha: number }, 'uAlpha'>('uAlpha'),
      },
      blend: {
        enable: true,
        func: {
          srcRGB: 'src alpha',
          srcAlpha: 1,
          dstRGB: 'one minus src alpha',
          dstAlpha: 1,
        },
      },
      count: BEAM_VERTEX_COUNT,
      primitive: 'triangles',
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
      cameraPosition: Vec3,
    ): void {
      // --- Railgun beams (lines) ---
      const liveBeams: ActiveBeam[] = [];
      for (const beam of activeBeams) {
        if (time >= beam.endTime) {
          continue;
        }
        liveBeams.push(beam);
      }
      activeBeams.length = 0;
      activeBeams.push(...liveBeams);

      for (const beam of activeBeams) {
        const lifetime = Math.max(1, beam.endTime - beam.startTime);
        const t = (time - beam.startTime) / lifetime;
        const alpha = Math.max(0, Math.min(1, 1 - t));
        if (alpha <= 0) {
          continue;
        }
        const sx = beam.start[0];
        const sy = beam.start[1];
        const sz = beam.start[2];
        const ex = beam.end[0];
        const ey = beam.end[1];
        const ez = beam.end[2];
        let dx = ex - sx;
        let dy = ey - sy;
        let dz = ez - sz;
        const len = Math.hypot(dx, dy, dz) || 1;
        dx /= len;
        dy /= len;
        dz /= len;

        // The shooter's camera sits on the authoritative origin. Offset the
        // visual start slightly down the ray so near-plane clipping does not
        // turn the tube into a screen-filling flash; observers still see the
        // beam emerge from the shooter's eye/aim line.
        let visualStartX = sx;
        let visualStartY = sy;
        let visualStartZ = sz;
        const cameraDistance = Math.hypot(
          sx - cameraPosition.x,
          sy - cameraPosition.y,
          sz - cameraPosition.z,
        );
        if (cameraDistance < 0.25) {
          const offset = Math.min(0.75, len * 0.5);
          visualStartX += dx * offset;
          visualStartY += dy * offset;
          visualStartZ += dz * offset;
        }
        // Perpendicular for beam thickness.
        let px = -dz;
        let py = 0;
        let pz = dx;
        let plen = Math.hypot(px, py, pz);
        if (plen < 1e-4) {
          px = 1;
          py = 0;
          pz = 0;
          plen = 1;
        }
        px /= plen;
        py /= plen;
        pz /= plen;

        // Second perpendicular (cross dir x perp) for a cross-shaped beam visible from any angle.
        let qx = dy * pz - dz * py;
        let qy = dz * px - dx * pz;
        let qz = dx * py - dy * px;
        const qlen = Math.hypot(qx, qy, qz) || 1;
        qx /= qlen;
        qy /= qlen;
        qz /= qlen;

        const makeTube = (radius: number): Float32Array => {
          const corners: Array<[number, number, number]> = [];
          for (let index = 0; index < 4; index += 1) {
            const angle = Math.PI / 4 + (index * Math.PI) / 2;
            const c = Math.cos(angle);
            const s = Math.sin(angle);
            corners.push([
              (px * c + qx * s) * radius,
              (py * c + qy * s) * radius,
              (pz * c + qz * s) * radius,
            ]);
          }

          // Four rectangular sides make a tube around the beam axis. Unlike
          // crossed planes through the axis, this remains visible when the
          // shooter's camera looks straight down the beam.
          const vertices: number[] = [];
          for (let index = 0; index < 4; index += 1) {
            const a = corners[index];
            const b = corners[(index + 1) % 4];
            vertices.push(
              visualStartX + a[0],
              visualStartY + a[1],
              visualStartZ + a[2],
              ex + a[0],
              ey + a[1],
              ez + a[2],
              ex + b[0],
              ey + b[1],
              ez + b[2],
              visualStartX + a[0],
              visualStartY + a[1],
              visualStartZ + a[2],
              ex + b[0],
              ey + b[1],
              ez + b[2],
              visualStartX + b[0],
              visualStartY + b[1],
              visualStartZ + b[2],
            );
          }
          return new Float32Array(vertices);
        };

        const drawPass = (
          radius: number,
          color: [number, number, number],
          a: number,
        ): void => {
          beamBuffer.subdata(makeTube(radius));
          drawBeam({ viewProjection, uColor: color, uAlpha: a });
          drawCalls += 1;
        };

        // Outer blue glow (thicker) + bright blue core.
        drawPass(0.14, [0.1, 0.35, 1.0], alpha * 0.22);
        drawPass(0.04, [0.55, 0.9, 1.0], alpha * 0.95);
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
      activeBeams: 0,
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
        humanoidRenderer.setShowHitboxes(showHitboxes);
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
        const animTimeSeconds = now() / 1000; // seconds for animation cycle
        humanoidRenderer.render(viewProjection, frame.players, animTimeSeconds);
        drawCalls += humanoidRenderer.getDrawCalls();

        // Draw and age combat cosmetic effects.
        const t = now();
        drawCombatEffects(viewProjection, t, frame.camera.position);

        diagnostics.drawCalls = drawCalls;
        diagnostics.playerInstances = frame.players.length;
        diagnostics.activeBeams = activeBeams.length;
        diagnostics.frameCpuMs = performance.now() - startedAt;
      },
      /** Spawn a railgun beam trace (cosmetic only). */
      spawnBeam(
        start: [number, number, number],
        end: [number, number, number],
        durationMs: number,
      ): void {
        const startTime = now();
        activeBeams.push({
          start,
          end,
          startTime,
          endTime: startTime + durationMs,
        });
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
      /** Dev-only: toggle hitbox visualization. */
      toggleHitboxes(): void {
        showHitboxes = !showHitboxes;
        humanoidRenderer.setShowHitboxes(showHitboxes);
      },
      destroy(): void {
        if (destroyed) {
          return;
        }
        destroyed = true;
        staticBuffer.destroy();
        gridBuffer.destroy();
        humanoidRenderer.destroy();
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
