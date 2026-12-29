/** Combat HUD composition for SLUGGER Phase 2.
 *
 * Composes the health HUD, weapon selection and crosshair into a single
 * combat overlay. Owns wiring between combat network events, audio
 * feedback and the renderer.
 *
 * The HUD never decides authoritative outcomes — it only displays state
 * confirmed by the server (snapshots, damage events, shot results).
 */

import type {
  DamageEvent,
  DeathEvent,
  PickupEvent,
  RespawnEvent,
  ShotResult,
  WeaponId,
} from '../game/contract';
import { RAILGUN_DAMAGE } from '../game/contract';
import { createHealthHUD } from './ui';
import type { HealthHUD } from './ui';
import { createWeaponSelection } from './ui';
import type { WeaponSelectionUI } from './ui';
import { createCrosshair } from './ui';
import type { Crosshair } from './ui';
import { createCombatAudio } from './audio';

export interface CombatHUD {
  /** Update local player health from an authoritative snapshot/damage event. */
  setHealth(health: number): void;
  /** Set the product version string displayed in the HUD. */
  setVersion(version: string): void;
  /** Set the connection state (connected/disconnected + optional detail). */
  setConnectionState(connected: boolean, state?: string): void;
  /** Set the current FPS counter. */
  setFps(fps: number): void;
  /** Apply a confirmed damage event (colour + feedback + audio). */
  onDamageEvent(event: DamageEvent): void;
  /** Apply a confirmed shot result (crosshair hit feedback + audio). */
  onShotResult(event: ShotResult): void;
  /** Player died. */
  onDeathEvent(event: DeathEvent): void;
  /** Player respawned. */
  onRespawnEvent(event: RespawnEvent): void;
  /** Health pickup collected. */
  onPickupEvent(event: PickupEvent): void;
  /** Set the currently selected weapon. */
  setWeapon(weaponId: WeaponId): void;
  /** Destroy the HUD and release all resources. */
  destroy(): void;
}

/** Creates the composed combat HUD overlay. */
export function createCombatHUD(
  container: HTMLElement = document.body,
): CombatHUD {
  const healthHUD = createHealthHUD(container);
  const weaponUI = createWeaponSelection(container);
  const crosshair = createCrosshair(container);
  const audio = createCombatAudio();

  return {
    setHealth(health: number): void {
      healthHUD.setHealth(health);
    },
    setVersion(version: string): void {
      healthHUD.setVersion(version);
    },
    setConnectionState(connected: boolean, state?: string): void {
      healthHUD.setConnectionState(connected, state);
    },
    setFps(fps: number): void {
      healthHUD.setFps(fps);
    },

    onDamageEvent(event: DamageEvent): void {
      // Visual/audio feedback for the confirmed hit. Local health is updated
      // separately from authoritative snapshots (or by the caller when the
      // local player is the target), so other players' damage never changes
      // our health bar.
      const isKill = event.remainingHealth <= 0;
      const isRailgunHit = event.damage >= RAILGUN_DAMAGE;

      if (isKill) {
        healthHUD.showKillFeedback();
      } else {
        healthHUD.showWoundFeedback();
      }

      if (isRailgunHit) {
        audio.playRailgunHit(isKill);
      } else {
        audio.playNailgunHit();
      }

      // Server-confirmed headshot: cosmetic bone-crunch feedback. Plays on any
      // authoritative headshot (railgun kill or nailgun wound), never on body
      // hits and never on client-side prediction.
      if (event.hitLocation === 'head') {
        audio.playHeadshotSound();
      }
    },

    onShotResult(event: ShotResult): void {
      if (event.weaponId !== 'railgun') {
        return;
      }
      // Crosshair changes only after server confirmation of hit/miss.
      // Audio for the impact is played in onDamageEvent (the authoritative
      // damage event); the shot result is the confirmation signal only.
      crosshair.showHit(!!event.hit);
    },

    onDeathEvent(): void {
      audio.playDeath();
    },

    onRespawnEvent(): void {
      audio.playRespawn();
    },

    onPickupEvent(): void {
      audio.playPickup();
    },

    setWeapon(weaponId: WeaponId): void {
      weaponUI.setWeapon(weaponId);
    },

    destroy(): void {
      healthHUD.destroy();
      weaponUI.destroy();
      crosshair.destroy();
      audio.destroy();
    },
  };
}

export { createHealthHUD, createWeaponSelection, createCrosshair };
export type { HealthHUD, WeaponSelectionUI, Crosshair };
