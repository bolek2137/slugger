/** Client-side multiplayer boundary for SLUGGER Phase 1.
 *
 * This is a minimal disconnected stub. The server-side WebSocket runtime
 * (server/src/network/) is implemented, but the client transport adapter
 * that connects to it is not yet implemented. This stub satisfies the
 * `MultiplayerClient` interface from `../game/contract` so that the client
 * shell (main.ts) can be built and tested without a live connection.
 *
 * Once the client transport is implemented, replace this stub with a real
 * WebSocket adapter that sends validated input and receives authoritative
 * snapshots per `shared/protocol/PHASE1.md`.
 */

import type {
  ClientDiagnostics,
  ConnectionState,
  MultiplayerClient,
  SampledPlayer,
  SessionInfo,
  SnapshotInterpolator,
} from '../game/contract';

export const DEFAULT_SERVER_URL = 'ws://127.0.0.1:7777';

/** Minimal snapshot interpolator stub. No interpolation logic yet. */
export function createSnapshotInterpolator(): SnapshotInterpolator {
  return {
    push: () => {},
    sample: () => [],
    clear: () => {},
    size: 0,
  };
}

/** Creates a disconnected multiplayer client stub. */
export function createMultiplayerClient(): MultiplayerClient {
  let state: ConnectionState = 'disconnected';
  let lastError: string | null = null;

  return {
    localPlayerId: null,
    session: null,
    state,
    get diagnostics(): ClientDiagnostics {
      return {
        connectionState: state,
        localPlayerId: null,
        serverTick: 0,
        snapshotSequence: 0,
        bufferedSnapshots: 0,
        lastError,
      };
    },
    async connect(): Promise<SessionInfo> {
      state = 'closed';
      lastError =
        'client transport not implemented; server-side WebSocket runtime exists but client adapter is missing';
      throw new Error(lastError);
    },
    setMovementInput(): void {
      // No transport to send input through yet.
    },
    sample(): readonly SampledPlayer[] {
      return [];
    },
    close(): void {
      state = 'closed';
    },
  };
}
