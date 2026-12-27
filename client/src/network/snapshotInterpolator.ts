/** Snapshot interpolator for Phase 1.
 *
 * Receives authoritative snapshots from the server and linearly interpolates
 * player positions at render time. Implements the `SnapshotInterpolator`
 * interface from `../game/contract`.
 *
 * - Rejects stale/duplicate snapshots by tick/sequence.
 * - Keeps a bounded buffer (default 32).
 * - Applies a 100 ms presentation delay (tunable).
 * - Linearly interpolates positions between snapshots bracketing render time.
 * - Uses oldest/newest sample at buffer edges (no unbounded extrapolation).
 */

import type {
  SampledPlayer,
  SnapshotInterpolator,
  WorldSnapshot,
} from '../game/contract';

interface BufferedSnapshot {
  snapshot: WorldSnapshot;
  receivedAtMs: number;
}

export function createSnapshotInterpolator(options?: {
  interpolationDelayMs?: number;
  bufferSize?: number;
}): SnapshotInterpolator {
  const interpolationDelayMs = options?.interpolationDelayMs ?? 100;
  const bufferSize = options?.bufferSize ?? 32;
  const buffer: BufferedSnapshot[] = [];
  let lastAcceptedTick = -1;
  let lastAcceptedSequence = -1;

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

      buffer.push({ snapshot, receivedAtMs });
      while (buffer.length > bufferSize) {
        buffer.shift();
      }
    },

    sample(nowMs: number): readonly SampledPlayer[] {
      const targetTime = nowMs - interpolationDelayMs;

      // Find the two snapshots bracketing targetTime.
      let beforeIndex = -1;
      let afterIndex = -1;
      for (let i = 0; i < buffer.length; i += 1) {
        if (buffer[i].receivedAtMs <= targetTime) {
          beforeIndex = i;
        } else {
          afterIndex = i;
          break;
        }
      }

      // No usable samples.
      if (beforeIndex === -1 && afterIndex === -1) {
        return [];
      }

      // Only one side available: use the nearest sample without extrapolation.
      if (beforeIndex === -1) {
        return buffer[afterIndex].snapshot.players.map((p) => ({
          playerId: p.playerId,
          name: p.name,
          position: { ...p.position },
          velocity: { ...p.velocity },
          lifecycle: p.lifecycle,
          health: p.health,
          score: p.score,
          sleepingStartTick: p.sleepingStartTick,
        }));
      }
      if (afterIndex === -1) {
        return buffer[beforeIndex].snapshot.players.map((p) => ({
          playerId: p.playerId,
          name: p.name,
          position: { ...p.position },
          velocity: { ...p.velocity },
          lifecycle: p.lifecycle,
          health: p.health,
          score: p.score,
          sleepingStartTick: p.sleepingStartTick,
        }));
      }

      const before = buffer[beforeIndex];
      const after = buffer[afterIndex];
      const beforeTime = before.receivedAtMs;
      const afterTime = after.receivedAtMs;

      // Guard against zero/negative duration.
      const span = Math.max(afterTime - beforeTime, 1);
      const t = Math.min(Math.max((targetTime - beforeTime) / span, 0), 1);

      const beforePlayers = new Map(
        before.snapshot.players.map((p) => [p.playerId, p]),
      );
      const afterPlayers = new Map(
        after.snapshot.players.map((p) => [p.playerId, p]),
      );

      const result: SampledPlayer[] = [];
      for (const [playerId, beforePlayer] of beforePlayers) {
        const afterPlayer = afterPlayers.get(playerId);
        if (!afterPlayer) {
          // Player left between snapshots; use last known position.
          result.push({
            playerId,
            name: beforePlayer.name,
            position: { ...beforePlayer.position },
            velocity: { ...beforePlayer.velocity },
            lifecycle: beforePlayer.lifecycle,
            health: beforePlayer.health,
            score: beforePlayer.score,
            sleepingStartTick: beforePlayer.sleepingStartTick,
          });
          continue;
        }
        result.push({
          playerId,
          name: afterPlayer.name,
          position: {
            x:
              beforePlayer.position.x +
              (afterPlayer.position.x - beforePlayer.position.x) * t,
            y:
              beforePlayer.position.y +
              (afterPlayer.position.y - beforePlayer.position.y) * t,
            z:
              beforePlayer.position.z +
              (afterPlayer.position.z - beforePlayer.position.z) * t,
          },
          velocity: { ...afterPlayer.velocity },
          lifecycle: afterPlayer.lifecycle,
          health: afterPlayer.health,
          score: afterPlayer.score,
          sleepingStartTick: afterPlayer.sleepingStartTick,
        });
      }
      // Players that joined after the "before" snapshot but exist in "after"
      // appear at their "after" position (they weren't in "before" to track).
      for (const [playerId, afterPlayer] of afterPlayers) {
        if (!beforePlayers.has(playerId)) {
          result.push({
            playerId,
            name: afterPlayer.name,
            position: { ...afterPlayer.position },
            velocity: { ...afterPlayer.velocity },
            lifecycle: afterPlayer.lifecycle,
            health: afterPlayer.health,
            score: afterPlayer.score,
            sleepingStartTick: afterPlayer.sleepingStartTick,
          });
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
    },

    get size(): number {
      return buffer.length;
    },
  };
}
