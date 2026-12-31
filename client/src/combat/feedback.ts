/** Confirmed-shot cosmetic feedback.
 *
 * The server decides whether a shot happened and where the trace ends. The
 * client only renders that authoritative result; keeping the beam and sound
 * in one event handler prevents them from drifting out of sync.
 */

import type { ShotResult } from '../game/contract';
import { CLIENT_CONFIG } from '../config';

/** Railgun trace lifetime in milliseconds. */
export const RAILGUN_TRACE_DURATION_MS =
  CLIENT_CONFIG.weapons.railgun.traceDurationMs;

export interface ShotFeedbackRenderer {
  spawnBeam(
    start: [number, number, number],
    end: [number, number, number],
    durationMs: number,
  ): number;
}

export interface ShotFeedbackAudio {
  playRailgunFire(): void;
}

/** Renders and sounds immediate local railgun feedback. Returns the beam id. */
export function applyPredictedRailgunFeedback(
  renderer: ShotFeedbackRenderer,
  audio: ShotFeedbackAudio,
  origin: readonly [number, number, number],
  direction: readonly [number, number, number],
): number {
  const id = renderer.spawnBeam(
    [origin[0], origin[1], origin[2]],
    [
      origin[0] + direction[0] * 100,
      origin[1] + direction[1] * 100,
      origin[2] + direction[2] * 100,
    ],
    RAILGUN_TRACE_DURATION_MS,
  );
  audio.playRailgunFire();
  return id;
}

/** Renders the authoritative railgun trace and plays its discharge sound.
 *
 * Returns `true` when the event was a confirmed railgun shot. Other weapons
 * and non-shot events are ignored.
 */
export function applyConfirmedShotFeedback(
  event: ShotResult,
  renderer: ShotFeedbackRenderer,
  audio: ShotFeedbackAudio,
  playSound = true,
): boolean {
  if (event.weaponId !== 'railgun') {
    return false;
  }

  renderer.spawnBeam(
    [event.origin.x, event.origin.y, event.origin.z],
    [event.end.x, event.end.y, event.end.z],
    RAILGUN_TRACE_DURATION_MS,
  );
  if (playSound) {
    audio.playRailgunFire();
  }
  return true;
}
