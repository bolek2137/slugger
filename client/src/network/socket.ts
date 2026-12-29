/** WebSocket transport adapter for the SLUGGER Phase 2 client.
 *
 * Connects to the authoritative server, performs the version/protocol
 * handshake, sends validated input at the configured rate, and receives
 * authoritative snapshots and events. All protocol handling is isolated
 * here; the game layer never touches the WebSocket directly.
 */

import type {
  ClientDiagnostics,
  ConnectionState,
  DamageEvent,
  DeathEvent,
  InputState,
  PickupEvent,
  ProjectileSpawnEvent,
  RespawnEvent,
  ShotResult,
  Vec3,
  WeaponId,
} from '../game/contract';
import type { ServerHello, ServerMessage } from './protocol';
import {
  encodeClientHello,
  encodeClientInput,
  encodeClientFireCommand,
  encodeClientWakeCommand,
  ERROR_PRODUCT_VERSION_MISMATCH,
  ERROR_PROTOCOL_VERSION_MISMATCH,
  PROTOCOL_VERSION,
} from './protocol';
import { productVersion } from '../version';
import { encodeWeaponSelection } from './combat';

const HANDSHAKE_TIMEOUT_MS = 5000;

export interface SocketCallbacks {
  onHello: (hello: ServerHello) => void;
  onSnapshot: (snapshot: import('./protocol').WorldSnapshot) => void;
  onPlayerJoined: (playerId: number, serverTick: number) => void;
  onPlayerLeft: (playerId: number, serverTick: number) => void;
  onPong: (nonce: number, serverTick: number) => void;
  onError: (code: string, message: string) => void;
  onClose: () => void;
  onShotResult?: (event: ShotResult) => void;
  onDamageEvent?: (event: DamageEvent) => void;
  onDeathEvent?: (event: DeathEvent) => void;
  onRespawnEvent?: (event: RespawnEvent) => void;
  onPickupEvent?: (event: PickupEvent) => void;
  onProjectileSpawn?: (event: ProjectileSpawnEvent) => void;
}

export class GameSocket {
  private ws: WebSocket | null = null;
  private callbacks: SocketCallbacks;
  private state: ConnectionState = 'disconnected';
  private localPlayerId: number | null = null;
  private serverTick: number = 0;
  private lastError: string | null = null;
  private inputSequence = 0;
  private connectReject: ((error: Error) => void) | null = null;

  constructor(callbacks: SocketCallbacks) {
    this.callbacks = callbacks;
  }

  get connectionState(): ConnectionState {
    return this.state;
  }
  get playerId(): number | null {
    return this.localPlayerId;
  }
  get tick(): number {
    return this.serverTick;
  }
  get error(): string | null {
    return this.lastError;
  }

  async connect(url: string): Promise<void> {
    if (this.state !== 'disconnected' && this.state !== 'closed') {
      throw new Error(`socket already ${this.state}`);
    }

    this.state = 'connecting';
    this.lastError = null;

    const ws = new WebSocket(url);
    this.ws = ws;

    const handshakeTimeout = setTimeout(() => {
      if (
        ws.readyState === WebSocket.OPEN ||
        ws.readyState === WebSocket.CONNECTING
      ) {
        ws.close();
        this.fail('handshake timeout');
      }
    }, HANDSHAKE_TIMEOUT_MS);

    return new Promise<void>((resolve, reject) => {
      this.connectReject = reject;
      const onHandshakeComplete = () => {
        clearTimeout(handshakeTimeout);
        this.connectReject = null;
        resolve();
      };

      ws.binaryType = 'arraybuffer';

      ws.addEventListener('open', () => {
        const hello = encodeClientHello(productVersion(), PROTOCOL_VERSION);
        ws.send(hello);
      });

      ws.addEventListener('message', (event) => {
        if (typeof event.data !== 'string') {
          this.fail('binary frames are not supported');
          return;
        }
        const handled = this.handleText(event.data);
        if (handled === 'handshake-complete') {
          onHandshakeComplete();
        }
      });

      ws.addEventListener('close', () => {
        clearTimeout(handshakeTimeout);
        this.ws = null;
        if (this.state === 'connected') {
          this.state = 'closed';
          this.callbacks.onClose();
          return;
        }
        this.state = 'closed';
        this.callbacks.onClose();
        const reject = this.connectReject;
        this.connectReject = null;
        reject?.(new Error('WebSocket closed before handshake completed'));
      });

      ws.addEventListener('error', () => {
        // The close event will follow; don't reject here.
      });
    });
  }

  private handleText(text: string): 'handshake-complete' | void {
    let value: unknown;
    try {
      value = JSON.parse(text);
    } catch {
      this.fail('malformed message');
      return;
    }

    if (!isServerMessage(value)) {
      this.fail('unknown message type');
      return;
    }

    switch (value.type) {
      case 'hello': {
        if (value.productVersion !== productVersion()) {
          this.fail(
            `${ERROR_PRODUCT_VERSION_MISMATCH}: server is ${value.productVersion}, client is ${productVersion()}`,
          );
          return;
        }
        if (value.protocolVersion !== PROTOCOL_VERSION) {
          this.fail(
            `${ERROR_PROTOCOL_VERSION_MISMATCH}: server is ${value.protocolVersion}, client is ${PROTOCOL_VERSION}`,
          );
          return;
        }
        this.state = 'connected';
        this.localPlayerId = value.playerId;
        this.serverTick = value.serverTick;
        this.callbacks.onHello(value);
        return 'handshake-complete';
      }
      case 'snapshot': {
        this.serverTick = value.serverTick;
        this.callbacks.onSnapshot(value);
        break;
      }
      case 'playerJoined': {
        this.callbacks.onPlayerJoined(value.playerId, value.serverTick);
        break;
      }
      case 'playerLeft': {
        this.callbacks.onPlayerLeft(value.playerId, value.serverTick);
        break;
      }
      case 'pong': {
        this.callbacks.onPong(value.nonce, value.serverTick);
        break;
      }
      case 'projectileSpawn': {
        this.callbacks.onProjectileSpawn?.(value);
        break;
      }
      case 'error': {
        this.lastError = value.message;
        this.callbacks.onError(value.code, value.message);
        if (
          value.code === ERROR_PRODUCT_VERSION_MISMATCH ||
          value.code === ERROR_PROTOCOL_VERSION_MISMATCH
        ) {
          this.close();
        }
        break;
      }
      case 'shotResult': {
        this.callbacks.onShotResult?.(value as unknown as ShotResult);
        break;
      }
      case 'damageEvent': {
        this.callbacks.onDamageEvent?.(value as unknown as DamageEvent);
        break;
      }
      case 'deathEvent': {
        this.callbacks.onDeathEvent?.(value as unknown as DeathEvent);
        break;
      }
      case 'respawnEvent': {
        this.callbacks.onRespawnEvent?.(value as unknown as RespawnEvent);
        break;
      }
      case 'pickupEvent': {
        this.callbacks.onPickupEvent?.(value as unknown as PickupEvent);
        break;
      }
    }
  }

  private fail(message: string): void {
    this.lastError = message;
    this.state = 'closed';
    const ws = this.ws;
    this.ws = null;
    ws?.close();
    const reject = this.connectReject;
    this.connectReject = null;
    reject?.(new Error(message));
    this.callbacks.onError('invalid_message', message);
  }

  sendInput(input: InputState): void {
    const ws = this.ws;
    if (!ws || ws.readyState !== WebSocket.OPEN) {
      return;
    }
    this.inputSequence += 1;
    ws.send(
      encodeClientInput(
        this.inputSequence,
        input.moveX,
        input.moveZ,
        input.jump,
        input.aimYaw,
      ),
    );
  }

  sendWeaponSelection(weaponId: WeaponId): void {
    const ws = this.ws;
    if (!ws || ws.readyState !== WebSocket.OPEN) {
      return;
    }
    ws.send(encodeWeaponSelection(weaponId));
  }

  sendFireCommand(
    weaponId: WeaponId,
    aimDirection: Vec3,
    viewTick: number,
  ): void {
    const ws = this.ws;
    if (!ws || ws.readyState !== WebSocket.OPEN) {
      return;
    }
    this.inputSequence += 1;
    ws.send(
      encodeClientFireCommand(
        this.inputSequence,
        weaponId,
        aimDirection,
        viewTick,
      ),
    );
  }

  sendWakeCommand(): void {
    const ws = this.ws;
    if (!ws || ws.readyState !== WebSocket.OPEN) {
      return;
    }
    this.inputSequence += 1;
    ws.send(encodeClientWakeCommand(this.inputSequence));
  }

  close(): void {
    this.state = 'closed';
    const ws = this.ws;
    this.ws = null;
    ws?.close();
  }

  diagnostics(): ClientDiagnostics {
    return {
      connectionState: this.state,
      localPlayerId: this.localPlayerId,
      serverTick: this.serverTick,
      snapshotSequence: 0,
      bufferedSnapshots: 0,
      lastError: this.lastError,
    };
  }
}

function isServerMessage(value: unknown): value is ServerMessage {
  return (
    typeof value === 'object' &&
    value !== null &&
    'type' in value &&
    typeof (value as Record<string, unknown>).type === 'string'
  );
}
