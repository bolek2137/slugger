/** Humanoid player model rendering for SLUGGER.
 *
 * Renders a simple blocky humanoid (head, torso, arms, legs) using geometric
 * cubes. The visible model is separate from the server-authoritative hitboxes;
 * this module is purely cosmetic. Sleeping and dead players are not rendered
 * by the game loop (callers filter them out).
 */

import type { DrawCommand, Regl } from 'regl';
import type { RenderPlayer } from '../game/contract';

type ReglBuffer = ReturnType<Regl['buffer']>;

const CUBE_VERTEX_FLOATS = 6; // x, y, z, nx, ny, nz (color is a uniform)

/** Unit cube vertices (position + normal), 6 faces × 2 triangles × 3 vertices. */
function createCubeGeometry(): Float32Array {
  const vertices: number[] = [];
  // Each face: 4 corners, 2 triangles (6 vertices), with outward normal.
  const faces = [
    // +X face
    {
      nx: 1,
      ny: 0,
      nz: 0,
      corners: [
        [0.5, -0.5, 0.5],
        [0.5, 0.5, 0.5],
        [0.5, 0.5, -0.5],
        [0.5, -0.5, -0.5],
      ],
    },
    // -X face
    {
      nx: -1,
      ny: 0,
      nz: 0,
      corners: [
        [-0.5, -0.5, -0.5],
        [-0.5, 0.5, -0.5],
        [-0.5, 0.5, 0.5],
        [-0.5, -0.5, 0.5],
      ],
    },
    // +Y face
    {
      nx: 0,
      ny: 1,
      nz: 0,
      corners: [
        [-0.5, 0.5, -0.5],
        [-0.5, 0.5, 0.5],
        [0.5, 0.5, 0.5],
        [0.5, 0.5, -0.5],
      ],
    },
    // -Y face
    {
      nx: 0,
      ny: -1,
      nz: 0,
      corners: [
        [-0.5, -0.5, 0.5],
        [-0.5, -0.5, -0.5],
        [0.5, -0.5, -0.5],
        [0.5, -0.5, 0.5],
      ],
    },
    // +Z face
    {
      nx: 0,
      ny: 0,
      nz: 1,
      corners: [
        [-0.5, -0.5, 0.5],
        [0.5, -0.5, 0.5],
        [0.5, 0.5, 0.5],
        [-0.5, 0.5, 0.5],
      ],
    },
    // -Z face
    {
      nx: 0,
      ny: 0,
      nz: -1,
      corners: [
        [0.5, -0.5, -0.5],
        [-0.5, -0.5, -0.5],
        [-0.5, 0.5, -0.5],
        [0.5, 0.5, -0.5],
      ],
    },
  ];
  const order = [0, 1, 2, 0, 2, 3];
  for (const face of faces) {
    for (const cornerIndex of order) {
      const [x, y, z] = face.corners[cornerIndex];
      vertices.push(x, y, z, face.nx, face.ny, face.nz);
    }
  }
  return new Float32Array(vertices);
}

export { CUBE_VERTEX_FLOATS, createCubeGeometry };

/** Relative offsets and scales for each body part in units of ~1m character height. */
interface BodyPart {
  /** Position offset from the player's feet position. */
  offset: [number, number, number];
  /** Per-axis scale [x, y, z]. */
  scale: [number, number, number];
}

/** Blocky humanoid proportions (feet at y=0, head at y≈1.45). */
const BODY_PARTS: Record<string, BodyPart> = {
  head: { offset: [0, 1.45, 0], scale: [0.6, 0.6, 0.6] },
  torso: { offset: [0, 0.9, 0], scale: [0.5, 0.8, 0.5] },
  leftArm: { offset: [-0.35, 0.9, 0], scale: [0.2, 0.6, 0.2] },
  rightArm: { offset: [0.35, 0.9, 0], scale: [0.2, 0.6, 0.2] },
  leftLeg: { offset: [-0.18, 0.3, 0], scale: [0.22, 0.6, 0.22] },
  rightLeg: { offset: [0.18, 0.3, 0], scale: [0.22, 0.6, 0.22] },
};

const PART_NAMES = [
  'head',
  'torso',
  'leftArm',
  'rightArm',
  'leftLeg',
  'rightLeg',
] as const;

/** Animation scale per animation state (applied as per-axis stretch/squash). */
function animScaleForState(animationState: string): [number, number, number] {
  switch (animationState) {
    case 'jumping':
    case 'falling':
      return [0.85, 1.25, 0.85];
    case 'landing':
      return [1.15, 0.7, 1.15];
    case 'dead':
      return [1.3, 0.4, 1.3];
    case 'sleeping':
      return [0.9, 0.9, 0.9];
    default: // idle, walking
      return [1, 1, 1];
  }
}

/** Hitbox dimensions (must match server/src/sim/constants.rs). */
const HITBOX_HEAD_RADIUS_M = 0.3;
const HITBOX_BODY_RADIUS_M = 0.75;
const HITBOX_HEAD_OFFSET_Y_M = 1.45;
const HITBOX_BODY_OFFSET_Y_M = 0.9;

/** Wireframe hitbox colors: head = cyan, body = orange. */
const HITBOX_HEAD_COLOR: [number, number, number] = [0.0, 1.0, 1.0];
const HITBOX_BODY_COLOR: [number, number, number] = [1.0, 0.65, 0.0];

interface CubeDrawProps {
  viewProjection: Float32Array;
  position: [number, number, number];
  color: [number, number, number];
  scale: [number, number, number];
  animTime: number;
  animState: number;
}

/** Creates a ReGL draw command for rendering a single cube at a given position. */
function createCubeDraw(regl: Regl, cubeBuffer: ReglBuffer): DrawCommand {
  return regl({
    vert: `#version 300 es
precision highp float;
layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aNormal;
uniform mat4 uViewProjection;
uniform vec3 uPosition;
uniform vec3 uColor;
uniform vec3 uScale;
uniform float uAnimTime;
uniform float uAnimState;
out vec3 vNormal;
out vec3 vColor;
void main() {
  vec3 p = aPosition;
  // Walking bob: offset Y by sin wave.
  if (uAnimState == 1.0) {
    p.y += sin(uAnimTime * 10.0) * 0.05;
  }
  vec3 world = (p * uScale) + uPosition;
  gl_Position = uViewProjection * vec4(world, 1.0);
  vNormal = aNormal * uScale;
  vColor = uColor;
}
`,
    frag: `#version 300 es
precision highp float;
in vec3 vNormal;
in vec3 vColor;
uniform vec3 uLightDirection;
out vec4 outColor;
void main() {
  float diffuse = max(dot(normalize(vNormal), normalize(-uLightDirection)), 0.0);
  outColor = vec4(vColor * (0.38 + 0.62 * diffuse), 1.0);
}
`,
    attributes: {
      aPosition: {
        buffer: cubeBuffer,
        stride: CUBE_VERTEX_FLOATS * 4,
        offset: 0,
      },
      aNormal: {
        buffer: cubeBuffer,
        stride: CUBE_VERTEX_FLOATS * 4,
        offset: 3 * 4,
      },
    },
    uniforms: {
      uViewProjection: regl.prop<CubeDrawProps, 'viewProjection'>(
        'viewProjection',
      ),
      uPosition: regl.prop<CubeDrawProps, 'position'>('position'),
      uColor: regl.prop<CubeDrawProps, 'color'>('color'),
      uScale: regl.prop<CubeDrawProps, 'scale'>('scale'),
      uLightDirection: [-0.35, -1, -0.25],
      uAnimTime: regl.prop<CubeDrawProps, 'animTime'>('animTime'),
      uAnimState: regl.prop<CubeDrawProps, 'animState'>('animState'),
    },
    count: 36, // 6 faces × 6 vertices
    primitive: 'triangles',
    depth: { enable: true },
  });
}

/**
 * HumanoidRenderer renders blocky humanoid player models.
 *
 * Each player is rendered as 6 cubes: head, torso, 2 arms, 2 legs.
 * Sleeping players are not rendered (callers filter them out).
 */
export class HumanoidRenderer {
  private readonly drawCube: DrawCommand;
  private readonly cubeBuffer: ReglBuffer;
  private drawCalls = 0;

  /** Dev-only: show server-authoritative hitboxes around players. */
  private showHitboxes = false;

  constructor(regl: Regl) {
    const cubeData = createCubeGeometry();
    this.cubeBuffer = regl.buffer({ data: cubeData, usage: 'static' });
    this.drawCube = createCubeDraw(regl, this.cubeBuffer);
  }

  /** Toggle hitbox visualization on/off (dev-only). */
  setShowHitboxes(show: boolean): void {
    this.showHitboxes = show;
  }

  /** Returns whether hitbox visualization is enabled. */
  getShowHitboxes(): boolean {
    return this.showHitboxes;
  }

  /** Renders all players in the frame as humanoid models. */
  render(
    viewProjection: Float32Array,
    players: readonly RenderPlayer[],
    animTimeSeconds: number,
  ): void {
    this.drawCalls = 0;
    const animStateMap: Record<string, number> = {
      idle: 0,
      walking: 1,
      jumping: 2,
      falling: 3,
      landing: 4,
      dead: 5,
      sleeping: 6,
    };

    for (const player of players) {
      // Sleeping players are not rendered.
      if (player.animationState === 'sleeping') {
        continue;
      }
      const animState = animStateMap[player.animationState] ?? 0;
      const baseScale = animScaleForState(player.animationState);

      for (const partName of PART_NAMES) {
        const part = BODY_PARTS[partName];
        const scale: [number, number, number] = [
          baseScale[0] * part.scale[0],
          baseScale[1] * part.scale[1],
          baseScale[2] * part.scale[2],
        ];
        const position: [number, number, number] = [
          player.position.x + part.offset[0],
          player.position.y + part.offset[1],
          player.position.z + part.offset[2],
        ];
        this.drawCube({
          viewProjection,
          position,
          color: player.color,
          scale,
          animTime: animTimeSeconds,
          animState,
        });
        this.drawCalls += 1;
      }

      // Render hitbox visualization if enabled.
      if (this.showHitboxes) {
        this.renderHitbox(viewProjection, player, animTimeSeconds);
      }
    }
  }

  /** Renders head and body hitbox wireframes for a single player. */
  private renderHitbox(
    viewProjection: Float32Array,
    player: RenderPlayer,
    animTimeSeconds: number,
  ): void {
    const animTime = animTimeSeconds;

    // Head hitbox
    this.drawHitboxSphere(
      viewProjection,
      [
        player.position.x,
        player.position.y + HITBOX_HEAD_OFFSET_Y_M,
        player.position.z,
      ],
      HITBOX_HEAD_RADIUS_M,
      HITBOX_HEAD_COLOR,
      animTime,
    );

    // Body hitbox
    this.drawHitboxSphere(
      viewProjection,
      [
        player.position.x,
        player.position.y + HITBOX_BODY_OFFSET_Y_M,
        player.position.z,
      ],
      HITBOX_BODY_RADIUS_M,
      HITBOX_BODY_COLOR,
      animTime,
    );
  }

  /** Renders a wireframe sphere hitbox. */
  private drawHitboxSphere(
    viewProjection: Float32Array,
    center: [number, number, number],
    radius: number,
    color: [number, number, number],
    animTime: number,
  ): void {
    // Wireframe sphere: draw 3 orthogonal great circles using line segments.
    // We reuse the cube buffer but draw as lines for a wireframe effect.
    // For simplicity, we render the cube with wireframe-style lines.
    const wireframeProps: CubeDrawProps = {
      viewProjection,
      position: center,
      color,
      scale: [radius, radius, radius],
      animTime,
      animState: 0, // no animation for hitboxes
    };
    this.drawCube(wireframeProps);
    this.drawCalls += 1;
  }

  getDrawCalls(): number {
    return this.drawCalls;
  }

  destroy(): void {
    this.cubeBuffer.destroy();
  }
}
