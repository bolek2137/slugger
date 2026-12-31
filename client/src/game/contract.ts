/** Shared browser-side contracts for SLUGGER Phase 1. Lead-owned. */

import { CLIENT_CONFIG } from '../config';

export const PROTOCOL_VERSION = 4;
export const PRODUCT_VERSION = '0.14.0';
export const DEFAULT_SIMULATION_TICK_RATE_HZ = 120;
export const DEFAULT_SNAPSHOT_RATE_HZ = 30;
export const DEFAULT_INPUT_SEND_RATE_HZ = 60;
export const DEFAULT_INTERPOLATION_DELAY_MS = 100;

export interface Vec3 {
  x: number;
  y: number;
  z: number;
}

export interface ArenaConfig {
  halfExtent: number;
  height: number;
  playerRadius: number;
}

export const DEFAULT_ARENA: Readonly<ArenaConfig> = {
  halfExtent: 24,
  height: 45,
  playerRadius: 0.75,
};

/** Axis-aligned cover volume; matches server `ARENA_OBSTACLES`. */
export interface ObstacleBox {
  min: Vec3;
  max: Vec3;
}

/** Cover height = 1.5 × the 1.8 m gameplay character height. */
export const OBSTACLE_HEIGHT_M = 2.7;

export const ARENA_OBSTACLES: readonly ObstacleBox[] = [
  {
    min: { x: -11, y: 0, z: -2 },
    max: { x: -8, y: OBSTACLE_HEIGHT_M, z: 2 },
  },
  {
    min: { x: 8, y: 0, z: -2 },
    max: { x: 11, y: OBSTACLE_HEIGHT_M, z: 2 },
  },
  {
    min: { x: -2, y: 0, z: 9 },
    max: { x: 2, y: OBSTACLE_HEIGHT_M, z: 12 },
  },
];

export type LifecycleState = 'active' | 'dead' | 'sleeping';

export interface PlayerSnapshot {
  playerId: number;
  name: string;
  position: Vec3;
  velocity: Vec3;
  lifecycle: LifecycleState;
  health: number;
  score: number;
  sleepingStartTick: number | null;
  lastInputSequence: number | null;
  aimYaw: number;
}

export interface WorldSnapshot {
  serverTick: number;
  snapshotSequence: number;
  players: readonly PlayerSnapshot[];
}

export interface SessionInfo {
  productVersion: string;
  protocolVersion: number;
  playerId: number;
  tickRate: number;
  snapshotRate: number;
  arena: ArenaConfig;
  serverTick: number;
}

export interface SampledPlayer {
  playerId: number;
  name: string;
  position: Vec3;
  velocity: Vec3;
  lifecycle: LifecycleState;
  health: number;
  score: number;
  sleepingStartTick: number | null;
  /** Cosmetic camera yaw from the authoritative snapshot. */
  aimYaw: number;
  /** Cosmetic animation state (computed by main.ts from velocity/lifecycle). */
  animationState?:
    | 'idle'
    | 'walking'
    | 'jumping'
    | 'falling'
    | 'landing'
    | 'dead'
    | 'sleeping';
}

export interface SnapshotInterpolator {
  push(snapshot: WorldSnapshot, receivedAtMs: number): void;
  sample(nowMs: number): readonly SampledPlayer[];
  clear(): void;
  readonly size: number;
}

export interface InputState {
  /** World-space XZ intention. Each axis is in [-1, 1], magnitude <= 1. */
  moveX: number;
  moveZ: number;
  /** Discrete jump intent from Mouse 2 (true on press frame; server
   *  validates grounded). One jump per press; holding does not repeat. */
  jump: boolean;
  /** Cosmetic camera yaw in radians, synchronized for model facing. */
  aimYaw: number;
}

export interface MovementKeys {
  forward: boolean;
  backward: boolean;
  left: boolean;
  right: boolean;
}

export type ConnectionState =
  'disconnected' | 'connecting' | 'connected' | 'closed';

export interface ClientDiagnostics {
  connectionState: ConnectionState;
  localPlayerId: number | null;
  serverTick: number;
  snapshotSequence: number;
  bufferedSnapshots: number;
  lastError: string | null;
}

export interface MultiplayerClient {
  readonly localPlayerId: number | null;
  readonly session: SessionInfo | null;
  readonly state: ConnectionState;
  readonly diagnostics: ClientDiagnostics;
  connect(url: string): Promise<SessionInfo>;
  setMovementInput(state: InputState): void;
  sample(nowMs: number): readonly SampledPlayer[];
  close(): void;
}

export interface CameraState {
  position: Vec3;
  /** Yaw 0 looks toward -Z; positive yaw turns toward +X. Radians. */
  yaw: number;
  /** Positive pitch looks upward. Radians. */
  pitch: number;
  fovYRadians: number;
}

export interface RenderPlayer {
  playerId: number;
  position: Vec3;
  velocity: Vec3;
  color: readonly [number, number, number];
  isLocal: boolean;
  /** Cosmetic camera yaw; renderer converts it to model-facing yaw. */
  aimYaw: number;
  /** Cosmetic animation state derived from velocity and lifecycle. */
  animationState:
    | 'idle'
    | 'walking'
    | 'jumping'
    | 'falling'
    | 'landing'
    | 'dead'
    | 'sleeping';
}

/** Threshold below which a grounded player is considered idle (not walking). */
export const IDLE_SPEED_THRESHOLD = 0.05;

/** Threshold above which vertical velocity indicates jumping vs falling. */
export const JUMP_VELOCITY_THRESHOLD = 0.1;

export interface ScoreboardEntry {
  playerId: number;
  name: string;
  score: number;
  isLocal: boolean;
}

export interface RenderFrame {
  serverTick: number;
  camera: CameraState;
  players: readonly RenderPlayer[];
  /** Scoreboard rows rendered inside the WebGL game frame. */
  scoreboard: readonly ScoreboardEntry[];
  /** Measured presentation delta for cosmetic effects; never advances gameplay. */
  deltaSeconds: number;
}

export interface RendererDiagnostics {
  drawCalls: number;
  playerInstances: number;
  /** Number of live railgun traces currently being rendered. */
  activeBeams: number;
  /** Number of live cosmetic nailgun projectiles. */
  activeProjectiles: number;
  frameCpuMs: number;
}

export interface GameRenderer {
  render(frame: RenderFrame): void;
  resize(): void;
  diagnostics(): RendererDiagnostics;
  destroy(): void;
}

export interface CameraController {
  update(target: Vec3 | null, deltaSeconds: number): CameraState;
  state(): CameraState;
  destroy(): void;
}

export const PLAYER_COLORS: readonly (readonly [number, number, number])[] = [
  [0.15, 0.8, 1.0],
  [1.0, 0.42, 0.18],
  [0.45, 1.0, 0.35],
  [1.0, 0.3, 0.65],
  [0.7, 0.45, 1.0],
  [1.0, 0.85, 0.2],
  [0.2, 1.0, 0.75],
  [1.0, 0.55, 0.55],
];

/** Stable distinct color per identity, independent of join order on a client. */
export function playerColor(
  playerId: number,
): readonly [number, number, number] {
  const index = Math.abs(Math.trunc(playerId) - 1) % PLAYER_COLORS.length;
  return PLAYER_COLORS[index];
}

/** Normalizes diagonal keyboard input without changing analog direction. */
export function normalizeInput(moveX: number, moveZ: number): InputState {
  if (!Number.isFinite(moveX) || !Number.isFinite(moveZ)) {
    return { moveX: 0, moveZ: 0, jump: false, aimYaw: 0 };
  }
  const magnitude = Math.hypot(moveX, moveZ);
  if (magnitude > 1) {
    return {
      moveX: moveX / magnitude,
      moveZ: moveZ / magnitude,
      jump: false,
      aimYaw: 0,
    };
  }
  return { moveX, moveZ, jump: false, aimYaw: 0 };
}

/**
 * Maps camera-relative WASD to world XZ. W at yaw 0 points toward -Z.
 * The result is suitable for the validated input protocol.
 */
export function inputForCameraYaw(keys: MovementKeys, yaw: number): InputState {
  const forwardAmount = Number(keys.forward) - Number(keys.backward);
  const strafeAmount = Number(keys.right) - Number(keys.left);
  const forwardX = Math.sin(yaw);
  const forwardZ = -Math.cos(yaw);
  const rightX = Math.cos(yaw);
  const rightZ = Math.sin(yaw);
  const input = normalizeInput(
    rightX * strafeAmount + forwardX * forwardAmount,
    rightZ * strafeAmount + forwardZ * forwardAmount,
  );
  return { ...input, aimYaw: yaw };
}

/**
 * Derives the cosmetic animation state for a player from their sampled
 * snapshot. Pure function; no server authority involved.
 *
 * - sleeping/dead: animation state matches lifecycle directly.
 * - grounded (not sleeping/dead): walking if horizontal speed exceeds
 *   IDLE_SPEED_THRESHOLD, otherwise idle.
 * - airborne (not sleeping/dead): jumping if vertical velocity is positive,
 *   falling if negative.
 * - landing is a transient state set by the caller (main.ts) when a player
 *   transitions from airborne to grounded.
 */
export function computeAnimationState(
  player: SampledPlayer,
  previousAnimationState:
    | 'idle'
    | 'walking'
    | 'jumping'
    | 'falling'
    | 'landing'
    | 'dead'
    | 'sleeping'
    | null,
):
  'idle' | 'walking' | 'jumping' | 'falling' | 'landing' | 'dead' | 'sleeping' {
  if (player.lifecycle === 'sleeping') {
    return 'sleeping';
  }
  if (player.lifecycle === 'dead') {
    return 'dead';
  }

  // Grounded: near-zero vertical velocity (on the floor).
  const grounded = Math.abs(player.velocity.y) < JUMP_VELOCITY_THRESHOLD;

  if (!grounded) {
    return player.velocity.y > 0 ? 'jumping' : 'falling';
  }

  // Grounded: check if we just landed (previous was jumping/falling).
  if (
    previousAnimationState === 'jumping' ||
    previousAnimationState === 'falling'
  ) {
    return 'landing';
  }

  const speedSq =
    player.velocity.x * player.velocity.x +
    player.velocity.z * player.velocity.z;
  const speed = Math.sqrt(speedSq);
  return speed > IDLE_SPEED_THRESHOLD ? 'walking' : 'idle';
}

/* ========================================================================
   Phase 2 combat contracts (Lead-owned).
   These types are shared between client and server via the protocol.
   The client sends intentions (weapon selection, fire commands); the
   server responds with authoritative state and events.
   ======================================================================== */

/** Weapon identifier. */
export type WeaponId = 'railgun' | 'nailgun';

/** Weapon selection state for a player. */
export interface WeaponState {
  selected: WeaponId;
  railgunChargeStartMs: number | null; // null when not charging
  /** Local timestamp (ms) when railgun recovery ends; null when not recovering. */
  railgunRecoveryEndMs: number | null;
}

/** Client → server: weapon selection intent. */
export interface WeaponSelection {
  type: 'weaponSelect';
  weaponId: WeaponId;
}

/** Client → server: fire command intent. */
export interface FireCommand {
  type: 'fireCommand';
  sequence: number;
  weaponId: WeaponId;
  aimDirection: Vec3; // normalized aim vector
  viewTick: number; // server-validatable tick reference
}

/** Server → client: confirmed shot result. */
export interface ShotResult {
  type: 'shotResult';
  sequence: number;
  shooterId: number;
  weaponId: WeaponId;
  origin: Vec3;
  end: Vec3;
  hit: boolean;
  targetId: number | null;
  serverTick: number;
}

/** Server → client: authoritative damage event. */
export interface DamageEvent {
  type: 'damageEvent';
  eventId: number;
  attackerId: number;
  targetId: number;
  damage: number;
  remainingHealth: number;
  knockback: Vec3;
  serverTick: number;
  /** Which hitbox was struck: head or body. Server-authoritative. */
  hitLocation: 'head' | 'body';
}

/** Server → client: player death. */
export interface DeathEvent {
  type: 'deathEvent';
  playerId: number;
  serverTick: number;
}

/** Server → client: player respawn. */
export interface RespawnEvent {
  type: 'respawnEvent';
  playerId: number;
  serverTick: number;
}

/** Server → client: health pickup event. */
export interface PickupEvent {
  type: 'pickupEvent';
  pickupId: number;
  collectedBy: number | null;
  serverTick: number;
}

/** Server → client: projectile state snapshot entry. */
export interface ProjectileState {
  projectileId: number;
  position: Vec3;
  velocity: Vec3;
  weaponId: WeaponId;
}

/** Server → client: a projectile was spawned by a player. */
export interface ProjectileSpawnEvent {
  type: 'projectileSpawn';
  projectileId: number;
  ownerId: number;
  position: Vec3;
  velocity: Vec3;
  weaponId: WeaponId;
  serverTick: number;
}

/** Server → client: health pickup snapshot entry. */
export interface HealthPickupState {
  pickupId: number;
  position: Vec3;
  collected: boolean;
}

/** Extended world snapshot with combat state. */
export interface CombatSnapshot extends WorldSnapshot {
  projectiles: readonly ProjectileState[];
  healthPickups: readonly HealthPickupState[];
}

/** Default weapon state for a new player. */
export const DEFAULT_WEAPON_STATE: WeaponState = {
  selected: 'railgun',
  railgunChargeStartMs: null,
  railgunRecoveryEndMs: null,
};

/** Railgun charge duration in milliseconds. */
export const RAILGUN_CHARGE_MS = 2000;
/** Railgun post-shot recovery duration in milliseconds (authoritative). */
export const RAILGUN_RECOVERY_MS = 3000;

/** Legacy nailgun muzzle offset; all weapons now share the eye-origin path. */
export const NAILGUN_MUZZLE_OFFSET_M = 0.0;

/** Railgun damage per hit. */
export const RAILGUN_DAMAGE = 100;

/** Nailgun damage per hit. */
export const NAILGUN_DAMAGE = 5;

/** Nailgun headshot damage in HP (a body hit is `NAILGUN_DAMAGE` = 5 HP). */
export const NAILGUN_HEADSHOT_DAMAGE = 30;

/** Nailgun projectile speed in metres per second (mirrors server config). */
export const NAILGUN_PROJECTILE_SPEED =
  CLIENT_CONFIG.weapons.nailgun.projectileSpeedMps;

/** Maximum sleeping duration in milliseconds (5 seconds). */
export const SLEEPING_MAX_MS = 5000;

/** Client → server: wake/respawn intent from sleeping state. */
export interface WakeCommand {
  type: 'wakeCommand';
  sequence: number;
}

/** Server → client: player entered sleeping state. */
export interface SleepingEvent {
  type: 'sleepingEvent';
  playerId: number;
  sleepingStartMs: number;
  maxSleepingMs: number;
}

/** Client → server combat message union (includes wake command). */
export type ClientCombatMessage = WeaponSelection | FireCommand | WakeCommand;

/** Server → client combat event union (includes sleeping event). */
export type ServerCombatEvent =
  | ShotResult
  | DamageEvent
  | DeathEvent
  | SleepingEvent
  | RespawnEvent
  | PickupEvent
  | ProjectileSpawnEvent;
