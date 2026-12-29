/** Phase 1 WebSocket JSON protocol (client side).
 *
 * Mirrors the server contract in `shared/protocol/PHASE1.md`. All messages
 * are camelCase JSON text frames with a `type` discriminator.
 */

import type {
  ClientCombatMessage,
  DamageEvent,
  DeathEvent,
  PickupEvent,
  ProjectileSpawnEvent,
  RespawnEvent,
  ShotResult,
  ServerCombatEvent,
} from '../game/contract';

export const PROTOCOL_VERSION = 4;
export const DEFAULT_SERVER_URL = 'wss://blaze.pl:10003';
export const MAX_CLIENT_MESSAGE_BYTES = 4096;

export const ERROR_INVALID_MESSAGE = 'invalid_message';
export const ERROR_MESSAGE_TOO_LARGE = 'message_too_large';
export const ERROR_BINARY_FRAME = 'binary_frame';
export const ERROR_HANDSHAKE_REQUIRED = 'handshake_required';
export const ERROR_HANDSHAKE_TIMEOUT = 'handshake_timeout';
export const ERROR_PRODUCT_VERSION_MISMATCH = 'product_version_mismatch';
export const ERROR_PROTOCOL_VERSION_MISMATCH = 'protocol_version_mismatch';
export const ERROR_STALE_INPUT = 'stale_input';
export const ERROR_INVALID_INPUT = 'invalid_input';
export const ERROR_UNKNOWN_PLAYER = 'unknown_player';
export const ERROR_SERVER_SHUTDOWN = 'server_shutdown';

export interface ClientHello {
  type: 'hello';
  productVersion: string;
  protocolVersion: number;
}

export interface ClientInput {
  type: 'input';
  sequence: number;
  moveX: number;
  moveZ: number;
  jump: boolean;
  aimYaw: number;
}

export interface ClientPing {
  type: 'ping';
  nonce: number;
}

export interface ClientWeaponSelection {
  type: 'weaponSelect';
  weaponId: 'railgun' | 'nailgun';
}

/** Client → server: wake/respawn intent from sleeping state. */
export interface ClientWakeCommand {
  type: 'wakeCommand';
  sequence: number;
}

export interface ClientFireCommand {
  type: 'fireCommand';
  sequence: number;
  weaponId: 'railgun' | 'nailgun';
  aimDirection: { x: number; y: number; z: number };
  viewTick: number;
}

export type ClientMessage =
  | ClientHello
  | ClientInput
  | ClientPing
  | ClientWeaponSelection
  | ClientWakeCommand
  | ClientFireCommand;

export interface ServerHello {
  type: 'hello';
  productVersion: string;
  protocolVersion: number;
  playerId: number;
  tickRate: number;
  snapshotRate: number;
  arena: { halfExtent: number; height: number; playerRadius: number };
  serverTick: number;
}

export interface PlayerSnapshot {
  playerId: number;
  name: string;
  position: { x: number; y: number; z: number };
  velocity: { x: number; y: number; z: number };
  lifecycle: 'active' | 'dead' | 'sleeping';
  health: number;
  score: number;
  sleepingStartTick: number | null;
  lastInputSequence: number | null;
  aimYaw: number;
}

export interface WorldSnapshot {
  type: 'snapshot';
  serverTick: number;
  snapshotSequence: number;
  players: PlayerSnapshot[];
}

export interface PlayerJoined {
  type: 'playerJoined';
  playerId: number;
  serverTick: number;
}

export interface PlayerLeft {
  type: 'playerLeft';
  playerId: number;
  serverTick: number;
}

export interface Pong {
  type: 'pong';
  nonce: number;
  serverTick: number;
}

export interface ServerError {
  type: 'error';
  code: string;
  message: string;
}

export type ServerMessage =
  | ServerHello
  | WorldSnapshot
  | PlayerJoined
  | PlayerLeft
  | Pong
  | ServerError
  | ShotResult
  | DamageEvent
  | DeathEvent
  | RespawnEvent
  | PickupEvent
  | ProjectileSpawnEvent;

export function encodeClientHello(
  productVersion: string,
  protocolVersion: number,
): string {
  return JSON.stringify({
    type: 'hello',
    productVersion,
    protocolVersion,
  });
}

export function encodeClientInput(
  sequence: number,
  moveX: number,
  moveZ: number,
  jump: boolean,
  aimYaw = 0,
): string {
  return JSON.stringify({
    type: 'input',
    sequence,
    moveX,
    moveZ,
    jump,
    aimYaw,
  });
}

export function encodeClientPing(nonce: number): string {
  return JSON.stringify({ type: 'ping', nonce });
}

export function encodeClientWeaponSelection(
  weaponId: 'railgun' | 'nailgun',
): string {
  return JSON.stringify({ type: 'weaponSelect', weaponId });
}

export function encodeClientWakeCommand(sequence: number): string {
  return JSON.stringify({ type: 'wakeCommand', sequence });
}

export function encodeClientFireCommand(
  sequence: number,
  weaponId: 'railgun' | 'nailgun',
  aimDirection: { x: number; y: number; z: number },
  viewTick: number,
): string {
  return JSON.stringify({
    type: 'fireCommand',
    sequence,
    weaponId,
    aimDirection,
    viewTick,
  });
}

/** Re-export the shared combat message unions from the game contract. */
export type { ClientCombatMessage, ServerCombatEvent };

export function isServerMessage(value: unknown): value is ServerMessage {
  return (
    typeof value === 'object' &&
    value !== null &&
    'type' in value &&
    typeof (value as Record<string, unknown>).type === 'string'
  );
}
