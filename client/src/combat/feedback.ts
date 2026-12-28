/** Confirmed-shot cosmetic feedback.
 *
 * The server decides whether a shot happened and where the trace ends. The
 * client only renders that authoritative result; keeping the beam and sound
 * in one event handler prevents them from drifting out of sync.
 */

import type { ShotResult } from '../game/contract';

/** Railgun trace lifetime in milliseconds. */
export const RAILGUN_TRACE_DURATION_MS = 1000;

export interface ShotFeedbackRenderer {
  spawnBeam(
    start: [number, number, number],
    end: [number, number, number],
    durationMs: number,
  ): void;
}

export interface ShotFeedbackAudio {
  playRailgunFire(): void;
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
): boolean {
  if (event.weaponId !== 'railgun') {
    return false;
  }

  renderer.spawnBeam(
    [event.origin.x, event.origin.y, event.origin.z],
    [event.end.x, event.end.y, event.end.z],
    RAILGUN_TRACE_DURATION_MS,
  );
  audio.playRailgunFire();
  return true;
}
