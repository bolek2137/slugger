/** Humanoid player model rendering for SLUGGER.
 *
 * The visible model is a smooth, multi-part cosmetic character. It is separate
 * from the server-authoritative hitboxes: gameplay collision and hit
 * registration never depend on this geometry.
 */

import type { DrawCommand, Regl } from 'regl';
import type { RenderPlayer } from '../game/contract';
import { createSphereGeometry, sphereVertexCount } from './geometry';

type ReglBuffer = ReturnType<Regl['buffer']>;

const CUBE_VERTEX_FLOATS = 6; // x, y, z, nx, ny, nz (color is a uniform)
const SPHERE_SLICES = 16;
const SPHERE_STACKS = 12;
const SPHERE_VERTEX_COUNT = sphereVertexCount(SPHERE_SLICES, SPHERE_STACKS);

/** Walk-cycle cadence and blend response for responsive presentation. */
export const WALK_PHASE_RATE_RAD_S = 14.4;
export const WALK_BLEND_RESPONSE_PER_S = 16;

/** Unit cube vertices (position + normal), 6 faces × 2 triangles × 3 vertices. */
function createCubeGeometry(): Float32Array {
  const vertices: number[] = [];
  const faces = [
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

/** A single cosmetic body part. */
export type Limb =
  | 'leftThigh'
  | 'leftShin'
  | 'leftFoot'
  | 'rightThigh'
  | 'rightShin'
  | 'rightFoot'
  | 'leftArm'
  | 'rightArm';

export interface BodyPart {
  offset: readonly [number, number, number];
  scale: readonly [number, number, number];
  shape: 'box' | 'ellipsoid';
  color: 'team' | 'teamDark' | 'skin' | 'dark' | 'visor' | 'eye';
  /** Optional limb tag used by the procedural walk cycle. */
  limb?: Limb;
}

/**
 * Multi-part humanoid proportions. The head stays near the server's head
 * hitbox centre (1.45 m) and the body remains roughly 1.8 m tall.
 */
export const HUMANOID_PARTS: readonly BodyPart[] = [
  {
    offset: [0, 0.7, 0],
    scale: [0.46, 0.24, 0.3],
    shape: 'box',
    color: 'teamDark',
  },
  {
    offset: [0, 1.04, 0],
    scale: [0.58, 0.64, 0.34],
    shape: 'box',
    color: 'team',
  },
  {
    offset: [0, 1.27, 0],
    scale: [0.66, 0.22, 0.36],
    shape: 'box',
    color: 'team',
  },
  {
    offset: [-0.36, 1.28, 0],
    scale: [0.2, 0.18, 0.2],
    shape: 'ellipsoid',
    color: 'team',
  },
  {
    offset: [0.36, 1.28, 0],
    scale: [0.2, 0.18, 0.2],
    shape: 'ellipsoid',
    color: 'team',
  },
  {
    offset: [0, 1.36, 0],
    scale: [0.15, 0.22, 0.15],
    shape: 'ellipsoid',
    color: 'skin',
  },
  {
    offset: [0, 1.48, 0],
    scale: [0.32, 0.36, 0.32],
    shape: 'ellipsoid',
    color: 'skin',
  },
  {
    offset: [-0.085, 1.51, -0.326],
    scale: [0.035, 0.026, 0.018],
    shape: 'ellipsoid',
    color: 'eye',
  },
  {
    offset: [0.085, 1.51, -0.326],
    scale: [0.035, 0.026, 0.018],
    shape: 'ellipsoid',
    color: 'eye',
  },
  {
    offset: [-0.42, 1.04, 0],
    scale: [0.15, 0.3, 0.15],
    shape: 'ellipsoid',
    color: 'teamDark',
    limb: 'leftArm',
  },
  {
    offset: [0.42, 1.04, 0],
    scale: [0.15, 0.3, 0.15],
    shape: 'ellipsoid',
    color: 'teamDark',
    limb: 'rightArm',
  },
  {
    offset: [-0.44, 0.74, 0],
    scale: [0.12, 0.26, 0.12],
    shape: 'ellipsoid',
    color: 'teamDark',
    limb: 'leftArm',
  },
  {
    offset: [0.44, 0.74, 0],
    scale: [0.12, 0.26, 0.12],
    shape: 'ellipsoid',
    color: 'teamDark',
    limb: 'rightArm',
  },
  {
    offset: [-0.44, 0.46, 0],
    scale: [0.13, 0.15, 0.13],
    shape: 'ellipsoid',
    color: 'skin',
    limb: 'leftArm',
  },
  {
    offset: [0.44, 0.46, 0],
    scale: [0.13, 0.15, 0.13],
    shape: 'ellipsoid',
    color: 'skin',
    limb: 'rightArm',
  },
  {
    offset: [-0.16, 0.24, 0],
    scale: [0.2, 0.34, 0.2],
    shape: 'ellipsoid',
    color: 'teamDark',
    limb: 'leftThigh',
  },
  {
    offset: [0.16, 0.24, 0],
    scale: [0.2, 0.34, 0.2],
    shape: 'ellipsoid',
    color: 'teamDark',
    limb: 'rightThigh',
  },
  {
    offset: [-0.16, -0.34, 0],
    scale: [0.16, 0.24, 0.16],
    shape: 'ellipsoid',
    color: 'dark',
    limb: 'leftShin',
  },
  {
    offset: [0.16, -0.34, 0],
    scale: [0.16, 0.24, 0.16],
    shape: 'ellipsoid',
    color: 'dark',
    limb: 'rightShin',
  },
  {
    offset: [-0.16, -0.69, -0.05],
    scale: [0.2, 0.12, 0.32],
    shape: 'box',
    color: 'dark',
    limb: 'leftFoot',
  },
  {
    offset: [0.16, -0.69, -0.05],
    scale: [0.2, 0.12, 0.32],
    shape: 'box',
    color: 'dark',
    limb: 'rightFoot',
  },
];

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
    default:
      return [1, 1, 1];
  }
}

/** Hitbox dimensions (must match server/src/sim/constants.rs). */
const HITBOX_HEAD_RADIUS_M = 0.3;
const HITBOX_BODY_RADIUS_M = 0.75;
const HITBOX_HEAD_OFFSET_Y_M = 1.45;
const HITBOX_BODY_OFFSET_Y_M = 0.9;

const HITBOX_HEAD_COLOR: [number, number, number] = [0.0, 1.0, 1.0];
const HITBOX_BODY_COLOR: [number, number, number] = [1.0, 0.65, 0.0];

export type Rgb = [number, number, number];

export function shadeColor(color: readonly number[], factor: number): Rgb {
  return [
    Math.max(0, Math.min(1, color[0] * factor)),
    Math.max(0, Math.min(1, color[1] * factor)),
    Math.max(0, Math.min(1, color[2] * factor)),
  ];
}

/** Converts camera aim yaw to model-facing yaw. */
export function modelYawForAim(aimYaw: number): number {
  return -aimYaw;
}

/** Rotates an XZ offset to match the model's facing direction. */
export function rotateOffset(
  offset: readonly [number, number, number],
  yaw: number,
): [number, number, number] {
  const c = Math.cos(yaw);
  const s = Math.sin(yaw);
  return [
    c * offset[0] + s * offset[2],
    offset[1],
    -s * offset[0] + c * offset[2],
  ];
}

/**
 * Procedural walk-cycle offset for a limb part, in model-local space.
 * `blend` is 0 at idle and 1 at full walk, keeping transitions smooth.
 */
export function walkOffsetForPart(
  part: BodyPart,
  phase: number,
  blend: number,
): [number, number, number] {
  if (!part.limb || blend <= 0) {
    return [0, 0, 0];
  }
  const amount = Math.min(Math.max(blend, 0), 1);
  const isLeft = part.limb.startsWith('left');
  const isArm = part.limb.endsWith('Arm');
  const limbPhase = phase + (isLeft ? 0 : Math.PI) + (isArm ? Math.PI : 0);
  const swing = Math.sin(limbPhase);
  const lift = Math.max(0, Math.cos(limbPhase));

  let y = 0;
  let z: number;
  if (part.limb === 'leftThigh' || part.limb === 'rightThigh') {
    z = swing * 0.12;
  } else if (part.limb === 'leftShin' || part.limb === 'rightShin') {
    y = lift * 0.04;
    z = swing * 0.2;
  } else if (part.limb === 'leftFoot' || part.limb === 'rightFoot') {
    y = lift * 0.1;
    z = swing * 0.26;
  } else {
    // Arms swing opposite the same-side leg.
    z = swing * 0.12;
  }
  return [0, y * amount, z * amount];
}

function colorForPart(
  part: BodyPart,
  teamColor: readonly [number, number, number],
): Rgb {
  switch (part.color) {
    case 'team':
      return [teamColor[0], teamColor[1], teamColor[2]];
    case 'teamDark':
      return shadeColor(teamColor, 0.58);
    case 'skin':
      return [0.76, 0.58, 0.44];
    case 'visor':
      return [0.025, 0.07, 0.1];
    case 'eye':
      return [0.8, 0.96, 1.0];
    case 'dark':
      return [0.07, 0.08, 0.1];
  }
}

interface PartDrawProps {
  viewProjection: Float32Array;
  position: [number, number, number];
  color: Rgb;
  scale: [number, number, number];
  animTime: number;
  animState: number;
  yaw: number;
}

/** Creates a ReGL draw command for a static mesh used as a body part. */
function createPartDraw(
  regl: Regl,
  buffer: ReglBuffer,
  vertexCount: number,
): DrawCommand {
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
uniform float uYaw;
out vec3 vNormal;
out vec3 vColor;
void main() {
  vec3 p = aPosition;
  if (uAnimState == 1.0) {
    p.y += sin(uAnimTime * 10.0) * 0.035;
  }
  float c = cos(uYaw);
  float s = sin(uYaw);
  p = vec3(c * p.x + s * p.z, p.y, -s * p.x + c * p.z);
  vec3 world = (p * uScale) + uPosition;
  gl_Position = uViewProjection * vec4(world, 1.0);
  vec3 rotatedNormal = vec3(
    c * aNormal.x + s * aNormal.z,
    aNormal.y,
    -s * aNormal.x + c * aNormal.z
  );
  vNormal = rotatedNormal * uScale;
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
        buffer,
        stride: PART_VERTEX_FLOATS * 4,
        offset: 0,
      },
      aNormal: {
        buffer,
        stride: PART_VERTEX_FLOATS * 4,
        offset: 3 * 4,
      },
    },
    uniforms: {
      uViewProjection: regl.prop<PartDrawProps, 'viewProjection'>(
        'viewProjection',
      ),
      uPosition: regl.prop<PartDrawProps, 'position'>('position'),
      uColor: regl.prop<PartDrawProps, 'color'>('color'),
      uScale: regl.prop<PartDrawProps, 'scale'>('scale'),
      uLightDirection: [-0.35, -1, -0.25],
      uAnimTime: regl.prop<PartDrawProps, 'animTime'>('animTime'),
      uAnimState: regl.prop<PartDrawProps, 'animState'>('animState'),
      uYaw: regl.prop<PartDrawProps, 'yaw'>('yaw'),
    },
    count: vertexCount,
    primitive: 'triangles',
    depth: { enable: true },
  });
}

const PART_VERTEX_FLOATS = CUBE_VERTEX_FLOATS;

/**
 * HumanoidRenderer renders a smoother multi-part humanoid for each player.
 * All gameplay hitboxes remain server-authoritative and unchanged.
 */
export class HumanoidRenderer {
  private readonly drawBox: DrawCommand;
  private readonly drawEllipsoid: DrawCommand;
  private readonly cubeBuffer: ReglBuffer;
  private readonly ellipsoidBuffer: ReglBuffer;
  private drawCalls = 0;
  private showHitboxes = false;
  private readonly facingYaw = new Map<number, number>();
  private readonly walkPhase = new Map<number, number>();
  private readonly walkBlend = new Map<number, number>();
  private lastAnimTimeSeconds: number | null = null;

  constructor(regl: Regl) {
    this.cubeBuffer = regl.buffer({
      data: createCubeGeometry(),
      usage: 'static',
    });
    this.ellipsoidBuffer = regl.buffer({
      data: createSphereGeometry(SPHERE_SLICES, SPHERE_STACKS),
      usage: 'static',
    });
    this.drawBox = createPartDraw(regl, this.cubeBuffer, 36);
    this.drawEllipsoid = createPartDraw(
      regl,
      this.ellipsoidBuffer,
      SPHERE_VERTEX_COUNT,
    );
  }

  setShowHitboxes(show: boolean): void {
    this.showHitboxes = show;
  }

  getShowHitboxes(): boolean {
    return this.showHitboxes;
  }

  private drawPart(
    part: BodyPart,
    player: RenderPlayer,
    yaw: number,
    animTimeSeconds: number,
    animState: number,
    walkPhase: number,
    walkBlend: number,
  ): void {
    const walkOffset = walkOffsetForPart(part, walkPhase, walkBlend);
    const offset = rotateOffset(
      [
        part.offset[0] + walkOffset[0],
        part.offset[1] + walkOffset[1],
        part.offset[2] + walkOffset[2],
      ],
      yaw,
    );
    const animationScale = animScaleForState(player.animationState);
    const scale: [number, number, number] = [
      animationScale[0] * part.scale[0],
      animationScale[1] * part.scale[1],
      animationScale[2] * part.scale[2],
    ];
    const props: PartDrawProps = {
      viewProjection: this.currentViewProjection,
      position: [
        player.position.x + offset[0],
        player.position.y + offset[1],
        player.position.z + offset[2],
      ],
      color: colorForPart(part, player.color),
      scale,
      animTime: animTimeSeconds,
      animState,
      yaw,
    };
    if (part.shape === 'box') {
      this.drawBox(props);
    } else {
      this.drawEllipsoid(props);
    }
    this.drawCalls += 1;
  }

  private currentViewProjection: Float32Array = new Float32Array(16);

  render(
    viewProjection: Float32Array,
    players: readonly RenderPlayer[],
    animTimeSeconds: number,
  ): void {
    this.drawCalls = 0;
    this.currentViewProjection = viewProjection;
    const deltaSeconds =
      this.lastAnimTimeSeconds === null
        ? 0
        : Math.min(
            Math.max(animTimeSeconds - this.lastAnimTimeSeconds, 0),
            0.1,
          );
    this.lastAnimTimeSeconds = animTimeSeconds;
    const animStateMap: Record<string, number> = {
      idle: 0,
      walking: 1,
      jumping: 2,
      falling: 3,
      landing: 4,
      dead: 5,
      sleeping: 6,
    };
    const seen = new Set<number>();

    for (const player of players) {
      if (player.animationState === 'sleeping') {
        continue;
      }
      seen.add(player.playerId);
      const speed = Math.hypot(player.velocity.x, player.velocity.z);
      if (Number.isFinite(player.aimYaw)) {
        // Camera forward is +X at yaw π/2; model forward is local -Z.
        this.facingYaw.set(player.playerId, modelYawForAim(player.aimYaw));
      } else if (speed > 0.1) {
        this.facingYaw.set(
          player.playerId,
          Math.atan2(-player.velocity.x, -player.velocity.z),
        );
      }
      const yaw = this.facingYaw.get(player.playerId) ?? 0;
      const animState = animStateMap[player.animationState] ?? 0;
      const walkPhase =
        (this.walkPhase.get(player.playerId) ?? 0) +
        deltaSeconds * WALK_PHASE_RATE_RAD_S;
      this.walkPhase.set(player.playerId, walkPhase);
      const targetBlend = player.animationState === 'walking' ? 1 : 0;
      const previousBlend = this.walkBlend.get(player.playerId) ?? 0;
      const blendWeight =
        1 - Math.exp(-WALK_BLEND_RESPONSE_PER_S * deltaSeconds);
      const walkBlend =
        previousBlend + (targetBlend - previousBlend) * blendWeight;
      this.walkBlend.set(player.playerId, walkBlend);

      for (const part of HUMANOID_PARTS) {
        this.drawPart(
          part,
          player,
          yaw,
          animTimeSeconds,
          animState,
          walkPhase,
          walkBlend,
        );
      }

      if (this.showHitboxes) {
        this.renderHitbox(viewProjection, player, animTimeSeconds);
      }
    }

    for (const playerId of this.facingYaw.keys()) {
      if (!seen.has(playerId)) {
        this.facingYaw.delete(playerId);
      }
    }
    for (const playerId of this.walkPhase.keys()) {
      if (!seen.has(playerId)) {
        this.walkPhase.delete(playerId);
        this.walkBlend.delete(playerId);
      }
    }
  }

  /** Renders head and body hitbox wireframes for a single player. */
  private renderHitbox(
    viewProjection: Float32Array,
    player: RenderPlayer,
    animTimeSeconds: number,
  ): void {
    this.drawHitboxSphere(
      viewProjection,
      [
        player.position.x,
        player.position.y + HITBOX_HEAD_OFFSET_Y_M,
        player.position.z,
      ],
      HITBOX_HEAD_RADIUS_M,
      HITBOX_HEAD_COLOR,
      animTimeSeconds,
    );
    this.drawHitboxSphere(
      viewProjection,
      [
        player.position.x,
        player.position.y + HITBOX_BODY_OFFSET_Y_M,
        player.position.z,
      ],
      HITBOX_BODY_RADIUS_M,
      HITBOX_BODY_COLOR,
      animTimeSeconds,
    );
  }

  /** Renders a wireframe sphere hitbox (cosmetic debug aid only). */
  private drawHitboxSphere(
    viewProjection: Float32Array,
    center: [number, number, number],
    radius: number,
    color: [number, number, number],
    animTime: number,
  ): void {
    const wireframeProps: PartDrawProps = {
      viewProjection,
      position: center,
      color,
      scale: [radius, radius, radius],
      animTime,
      animState: 0,
      yaw: 0,
    };
    this.drawEllipsoid(wireframeProps);
    this.drawCalls += 1;
  }

  getDrawCalls(): number {
    return this.drawCalls;
  }

  destroy(): void {
    this.cubeBuffer.destroy();
    this.ellipsoidBuffer.destroy();
  }
}
