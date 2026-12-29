/** Client-side multiplayer boundary for SLUGGER Phase 2.
 *
 * Implements `MultiplayerClient` from `../game/contract` over a real
 * WebSocket connection to the authoritative server. Sends validated input
 * and receives authoritative snapshots, events, and version handshake.
 *
 * The server-side WebSocket runtime (server/src/network/) is the
 * authoritative endpoint; this client never decides gameplay outcomes.
 */

import type {
  ClientDiagnostics,
  ConnectionState,
  DamageEvent,
  DeathEvent,
  InputState,
  MultiplayerClient,
  PickupEvent,
  ProjectileSpawnEvent,
  RespawnEvent,
  SampledPlayer,
  SessionInfo,
  ShotResult,
  Vec3,
  WeaponId,
} from '../game/contract';
import { DEFAULT_SERVER_URL } from './protocol';
import { GameSocket } from './socket';
import { createSnapshotInterpolator } from './snapshotInterpolator';
import { createCombatNetwork } from './combat';

const INPUT_SEND_INTERVAL_MS = 1000 / 60; // 60 Hz

export { createSnapshotInterpolator, DEFAULT_SERVER_URL };

/** A multiplayer client extended with Phase 2 combat intention sending. */
export interface CombatClient extends MultiplayerClient {
  sendWeaponSelection(weaponId: WeaponId): void;
  sendFireCommand(
    weaponId: WeaponId,
    aimDirection: Vec3,
    viewTick: number,
  ): void;
  sendWakeCommand(): void;
  onShotResult(handler: (event: ShotResult) => void): void;
  onDamageEvent(handler: (event: DamageEvent) => void): void;
  onDeathEvent(handler: (event: DeathEvent) => void): void;
  onRespawnEvent(handler: (event: RespawnEvent) => void): void;
  onPickupEvent(handler: (event: PickupEvent) => void): void;
  onProjectileSpawn(handler: (event: ProjectileSpawnEvent) => void): void;
}

/** Creates a connected multiplayer client over WebSocket with combat support. */
export function createMultiplayerClient(): CombatClient {
  let session: SessionInfo | null = null;
  let interpolator = createSnapshotInterpolator();
  let latestInput: InputState = {
    moveX: 0,
    moveZ: 0,
    jump: false,
    aimYaw: 0,
  };
  /** Last input actually transmitted, so transient inputs (e.g. a single
   *  jump press pulse) are sent immediately instead of relying on the
   *  periodic timer, which can race with requestAnimationFrame and drop them. */
  let lastSentInput: InputState = {
    moveX: 0,
    moveZ: 0,
    jump: false,
    aimYaw: 0,
  };
  let sendTimer: ReturnType<typeof setInterval> | null = null;

  const combat = createCombatNetwork();

  const socket = new GameSocket({
    onHello: (hello) => {
      // The snapshot timeline uses the authoritative rate advertised by the
      // server, not a client-assumed constant.
      interpolator = createSnapshotInterpolator({ tickRate: hello.tickRate });
      session = {
        productVersion: hello.productVersion,
        protocolVersion: hello.protocolVersion,
        playerId: hello.playerId,
        tickRate: hello.tickRate,
        snapshotRate: hello.snapshotRate,
        arena: hello.arena,
        serverTick: hello.serverTick,
      };
      interpolator.clear();
    },
    onSnapshot: (snapshot) => {
      interpolator.push(snapshot, performance.now());
    },
    onPlayerJoined: () => {
      // Lifecycle handled by snapshots; event is for prompt cleanup.
    },
    onPlayerLeft: () => {
      // Lifecycle handled by snapshots; event is for prompt cleanup.
    },
    onPong: () => {
      // Ping/pong is for latency diagnostics; not needed for MVP.
    },
    ...combat.socketCallbacks,
    onError: (code, message) => {
      lastError = message;
      if (
        code === 'product_version_mismatch' ||
        code === 'protocol_version_mismatch'
      ) {
        state = 'closed';
      }
    },
    onClose: () => {
      state = 'closed';
      if (sendTimer) {
        clearInterval(sendTimer);
        sendTimer = null;
      }
    },
  });

  combat.bind(socket);

  let state: ConnectionState = 'disconnected';
  let lastError: string | null = null;
  let localPlayerId: number | null = null;

  return {
    get localPlayerId(): number | null {
      return localPlayerId;
    },
    get session(): SessionInfo | null {
      return session;
    },
    get state(): ConnectionState {
      return state;
    },
    get diagnostics(): ClientDiagnostics {
      return {
        connectionState: state,
        localPlayerId,
        serverTick: socket.tick,
        snapshotSequence: 0,
        bufferedSnapshots: interpolator.size,
        lastError,
      };
    },
    async connect(url: string = DEFAULT_SERVER_URL): Promise<SessionInfo> {
      if (state !== 'disconnected' && state !== 'closed') {
        throw new Error(`already ${state}`);
      }
      state = 'connecting';
      lastError = null;

      await socket.connect(url);

      state = 'connected';
      localPlayerId = socket.playerId;

      // Start the 60 Hz input send loop.
      let lastSend = performance.now();
      sendTimer = setInterval(() => {
        const now = performance.now();
        if (now - lastSend >= INPUT_SEND_INTERVAL_MS) {
          lastSend = now;
          socket.sendInput(latestInput);
        }
      }, INPUT_SEND_INTERVAL_MS);

      if (!session) {
        throw new Error('server did not send a valid ServerHello');
      }
      return session;
    },
    setMovementInput(state: InputState): void {
      latestInput = state;
      // Send transient inputs (jump press pulse) immediately so they cannot
      // be overwritten and lost before the next periodic send.
      if (
        state.moveX !== lastSentInput.moveX ||
        state.moveZ !== lastSentInput.moveZ ||
        state.jump !== lastSentInput.jump ||
        state.aimYaw !== lastSentInput.aimYaw
      ) {
        lastSentInput = { ...state };
        socket.sendInput(state);
      }
    },
    sendWeaponSelection(weaponId: WeaponId): void {
      combat.sendWeaponSelection(weaponId);
    },
    sendFireCommand(
      weaponId: WeaponId,
      aimDirection: Vec3,
      viewTick: number,
    ): void {
      combat.sendFireCommand(weaponId, aimDirection, viewTick);
    },
    sendWakeCommand(): void {
      combat.sendWakeCommand();
    },
    onShotResult(handler: (event: ShotResult) => void): void {
      combat.onShotResult(handler);
    },
    onDamageEvent(handler: (event: DamageEvent) => void): void {
      combat.onDamageEvent(handler);
    },
    onDeathEvent(handler: (event: DeathEvent) => void): void {
      combat.onDeathEvent(handler);
    },
    onRespawnEvent(handler: (event: RespawnEvent) => void): void {
      combat.onRespawnEvent(handler);
    },
    onPickupEvent(handler: (event: PickupEvent) => void): void {
      combat.onPickupEvent(handler);
    },
    onProjectileSpawn(handler: (event: ProjectileSpawnEvent) => void): void {
      combat.onProjectileSpawn(handler);
    },
    sample(nowMs: number): readonly SampledPlayer[] {
      return interpolator.sample(nowMs);
    },
    close(): void {
      if (sendTimer) {
        clearInterval(sendTimer);
        sendTimer = null;
      }
      socket.close();
      combat.destroy();
      state = 'closed';
    },
  };
}
