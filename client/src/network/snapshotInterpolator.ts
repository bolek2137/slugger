/** Snapshot interpolator for authoritative server snapshots.
 *
 * Presentation timing uses the server's 120 Hz tick timeline rather than raw
 * WebSocket arrival timestamps. Arrival times are used only to estimate the
 * client/server clock offset, slowly enough that packet jitter does not change
 * apparent movement speed.
 *
 * - Rejects stale/duplicate snapshots by tick/sequence.
 * - Keeps a bounded buffer (default 32).
 * - Applies a 100 ms presentation delay (configurable).
 * - Interpolates positions between snapshots on the server-tick timeline.
 * - Uses the closest sample at startup and bounded velocity extrapolation when
 *   the newest snapshot is briefly late. Extrapolation is cosmetic only.
 */

import type {
  PlayerSnapshot,
  SampledPlayer,
  SnapshotInterpolator,
  WorldSnapshot,
} from '../game/contract';
import { DEFAULT_SIMULATION_TICK_RATE_HZ } from '../game/contract';

interface BufferedSnapshot {
  snapshot: WorldSnapshot;
}

export interface SnapshotInterpolatorOptions {
  interpolationDelayMs?: number;
  bufferSize?: number;
  /** Authoritative simulation rate advertised by ServerHello. */
  tickRate?: number;
}

/** Maximum cosmetic extrapolation when the next snapshot is late. */
export const MAX_EXTRAPOLATION_MS = 75;

/** Slow clock-offset tracking avoids turning packet jitter into speed jitter. */
const CLOCK_OFFSET_TIME_CONSTANT_MS = 5000;

function clamp01(value: number): number {
  return Math.min(Math.max(value, 0), 1);
}

function copyPlayer(
  player: PlayerSnapshot,
  position: { x: number; y: number; z: number } = player.position,
): SampledPlayer {
  return {
    playerId: player.playerId,
    name: player.name,
    position: { ...position },
    velocity: { ...player.velocity },
    lifecycle: player.lifecycle,
    health: player.health,
    score: player.score,
    sleepingStartTick: player.sleepingStartTick,
    aimYaw: player.aimYaw ?? 0,
  };
}

function copyPlayers(snapshot: WorldSnapshot): SampledPlayer[] {
  return snapshot.players.map((player) => copyPlayer(player));
}

export function createSnapshotInterpolator(
  options?: SnapshotInterpolatorOptions,
): SnapshotInterpolator {
  const interpolationDelayMs = options?.interpolationDelayMs ?? 100;
  const bufferSize = options?.bufferSize ?? 32;
  const tickRate = options?.tickRate ?? DEFAULT_SIMULATION_TICK_RATE_HZ;
  if (!Number.isFinite(tickRate) || tickRate <= 0) {
    throw new RangeError('tickRate must be positive and finite');
  }
  const tickDurationMs = 1000 / tickRate;
  const buffer: BufferedSnapshot[] = [];
  let lastAcceptedTick = -1;
  let lastAcceptedSequence = -1;
  let clockOffsetMs: number | null = null;
  let lastTimingUpdateAtMs: number | null = null;

  const updateClockOffset = (
    serverTick: number,
    receivedAtMs: number,
  ): void => {
    const sampleOffsetMs = receivedAtMs - serverTick * tickDurationMs;
    if (clockOffsetMs === null || lastTimingUpdateAtMs === null) {
      clockOffsetMs = sampleOffsetMs;
      lastTimingUpdateAtMs = receivedAtMs;
      return;
    }

    const elapsedMs = Math.min(
      Math.max(receivedAtMs - lastTimingUpdateAtMs, 0),
      1000,
    );
    const blend = 1 - Math.exp(-elapsedMs / CLOCK_OFFSET_TIME_CONSTANT_MS);
    clockOffsetMs += (sampleOffsetMs - clockOffsetMs) * blend;
    lastTimingUpdateAtMs = receivedAtMs;
  };

  /** Uses the latest state plus a bounded amount of its reported velocity. */
  const extrapolateLatest = (
    targetServerTimeMs: number,
  ): readonly SampledPlayer[] => {
    const latest = buffer[buffer.length - 1].snapshot;
    const latestTimeMs = latest.serverTick * tickDurationMs;
    const extraMs = Math.min(
      Math.max(targetServerTimeMs - latestTimeMs, 0),
      MAX_EXTRAPOLATION_MS,
    );
    const dt = extraMs / 1000;
    return latest.players.map((player) =>
      copyPlayer(player, {
        x: player.position.x + player.velocity.x * dt,
        y: player.position.y + player.velocity.y * dt,
        z: player.position.z + player.velocity.z * dt,
      }),
    );
  };

  return {
    push(snapshot: WorldSnapshot, receivedAtMs: number): void {
      // Reject stale/duplicate snapshots.
      if (
        snapshot.serverTick <= lastAcceptedTick ||
        snapshot.snapshotSequence <= lastAcceptedSequence
      ) {
        return;
      }
      lastAcceptedTick = snapshot.serverTick;
      lastAcceptedSequence = snapshot.snapshotSequence;

      buffer.push({ snapshot });
      while (buffer.length > bufferSize) {
        buffer.shift();
      }
      updateClockOffset(snapshot.serverTick, receivedAtMs);
    },

    sample(nowMs: number): readonly SampledPlayer[] {
      if (buffer.length === 0 || !Number.isFinite(nowMs)) {
        return [];
      }

      const offsetMs = clockOffsetMs ?? 0;
      const targetServerTimeMs = nowMs - offsetMs - interpolationDelayMs;

      // Find the snapshots bracketing the presentation point on the
      // authoritative tick timeline. Arrival jitter does not affect this.
      let beforeIndex = -1;
      let afterIndex = -1;
      for (let i = 0; i < buffer.length; i += 1) {
        const snapshotTimeMs = buffer[i].snapshot.serverTick * tickDurationMs;
        if (snapshotTimeMs <= targetServerTimeMs) {
          beforeIndex = i;
        } else {
          afterIndex = i;
          break;
        }
      }

      // Startup: hold the oldest sample, never extrapolate backwards.
      if (beforeIndex === -1) {
        return copyPlayers(buffer[0].snapshot);
      }

      // The target is newer than every received snapshot. Briefly extrapolate
      // instead of freezing, with a hard cap for packet loss/stalls.
      if (afterIndex === -1) {
        return extrapolateLatest(targetServerTimeMs);
      }

      const before = buffer[beforeIndex].snapshot;
      const after = buffer[afterIndex].snapshot;
      const beforeTimeMs = before.serverTick * tickDurationMs;
      const afterTimeMs = after.serverTick * tickDurationMs;
      const span = Math.max(afterTimeMs - beforeTimeMs, 1);
      const t = clamp01((targetServerTimeMs - beforeTimeMs) / span);

      const beforePlayers = new Map(
        before.players.map((player) => [player.playerId, player]),
      );
      const afterPlayers = new Map(
        after.players.map((player) => [player.playerId, player]),
      );

      const result: SampledPlayer[] = [];
      for (const [playerId, beforePlayer] of beforePlayers) {
        const afterPlayer = afterPlayers.get(playerId);
        if (!afterPlayer) {
          // Player left between snapshots; use last known position.
          result.push(copyPlayer(beforePlayer));
          continue;
        }
        result.push(
          copyPlayer(afterPlayer, {
            x:
              beforePlayer.position.x +
              (afterPlayer.position.x - beforePlayer.position.x) * t,
            y:
              beforePlayer.position.y +
              (afterPlayer.position.y - beforePlayer.position.y) * t,
            z:
              beforePlayer.position.z +
              (afterPlayer.position.z - beforePlayer.position.z) * t,
          }),
        );
      }
      // Players that joined after the "before" snapshot appear at their
      // authoritative "after" position.
      for (const [playerId, afterPlayer] of afterPlayers) {
        if (!beforePlayers.has(playerId)) {
          result.push(copyPlayer(afterPlayer));
        }
      }

      // Sort by ascending player ID for deterministic render order.
      result.sort((a, b) => a.playerId - b.playerId);
      return result;
    },

    clear(): void {
      buffer.length = 0;
      lastAcceptedTick = -1;
      lastAcceptedSequence = -1;
      clockOffsetMs = null;
      lastTimingUpdateAtMs = null;
    },

    get size(): number {
      return buffer.length;
    },
  };
}
