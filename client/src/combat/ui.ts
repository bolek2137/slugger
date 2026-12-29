/** Combat UI for SLUGGER Phase 2.
 *
 * DOM-based heads-up display: health HUD (supports accumulated health above
 * 100 HP), weapon selection, and crosshair with server-confirmed hit
 * feedback. All UI is cosmetic and never decides authoritative outcomes.
 *
 * Colours follow the project's existing dark theme (#10131b background,
 * #f2f5fa text, #7ee3c7 accent).
 */

import type { WeaponId } from '../game/contract';

/** Health thresholds for HUD colouring. */
const HEALTH_OVERHEALTH = 100;
const HEALTH_WOUND = 50;

const COLOUR_OVERHEALTH = '#7ee3c7'; // green
const COLOUR_HEALTHY = '#f2f5fa'; // off-white
const COLOUR_WOUND = '#ffcf5c'; // yellow
const COLOUR_CRITICAL = '#ff6b6b'; // red
const COLOUR_DEAD = '#8c9ab5'; // gray

/** Creates a health HUD that displays accumulated health (uncapped, can exceed 100). */
export function createHealthHUD(
  container: HTMLElement = document.body,
): HealthHUD {
  const root = document.createElement('div');
  root.style.position = 'absolute';
  root.style.top = '1rem';
  root.style.left = '1rem';
  root.style.pointerEvents = 'none';
  root.style.zIndex = '10';
  root.style.fontFamily = 'system-ui, -apple-system, "Segoe UI", sans-serif';

  const barBg = document.createElement('div');
  barBg.style.position = 'relative';
  barBg.style.width = '220px';
  barBg.style.height = '32px';
  barBg.style.background = 'rgba(255,255,255,0.10)';
  barBg.style.borderRadius = '8px';
  barBg.style.overflow = 'hidden';

  const barFill = document.createElement('div');
  barFill.style.position = 'absolute';
  barFill.style.left = '0';
  barFill.style.bottom = '6px';
  barFill.style.height = '10px';
  barFill.style.width = '100%';
  barFill.style.background = COLOUR_HEALTHY;
  barFill.style.borderRadius = '5px';
  barFill.style.transition = 'width 0.15s ease, background-color 0.15s ease';

  const label = document.createElement('div');
  label.textContent = 'HEALTH';
  label.style.position = 'absolute';
  label.style.top = '4px';
  label.style.left = '8px';
  label.style.fontSize = '0.65rem';
  label.style.textTransform = 'uppercase';
  label.style.letterSpacing = '0.12em';
  label.style.color = 'rgba(255,255,255,0.55)';
  label.style.pointerEvents = 'none';
  label.style.zIndex = '2';

  const value = document.createElement('div');
  value.textContent = '100';
  value.style.position = 'absolute';
  value.style.top = '10px';
  value.style.left = '50%';
  value.style.transform = 'translateX(-50%)';
  value.style.fontSize = '1.2rem';
  value.style.fontWeight = '800';
  value.style.color = '#f2f5fa';
  value.style.textShadow = '0 0 10px rgba(0,0,0,0.7)';
  value.style.pointerEvents = 'none';
  value.style.zIndex = '2';
  value.style.whiteSpace = 'nowrap';

  const feedback = document.createElement('div');
  feedback.style.position = 'absolute';
  feedback.style.top = '0';
  feedback.style.left = '0';
  feedback.style.width = '100%';
  feedback.style.height = '100%';
  feedback.style.display = 'flex';
  feedback.style.alignItems = 'center';
  feedback.style.justifyContent = 'center';
  feedback.style.fontSize = '1rem';
  feedback.style.fontWeight = '800';
  feedback.style.opacity = '0';
  feedback.style.transition = 'opacity 0.2s ease, transform 0.2s ease';
  feedback.style.pointerEvents = 'none';
  feedback.style.zIndex = '3';

  barBg.appendChild(barFill);
  barBg.appendChild(label);
  barBg.appendChild(value);
  barBg.appendChild(feedback);
  root.appendChild(barBg);

  // Status strip: version, connection, FPS.
  const statusStrip = document.createElement('div');
  statusStrip.style.display = 'flex';
  statusStrip.style.gap = '12px';
  statusStrip.style.marginTop = '6px';
  statusStrip.style.fontSize = '0.7rem';
  statusStrip.style.fontFamily =
    'system-ui, -apple-system, "Segoe UI", sans-serif';
  statusStrip.style.letterSpacing = '0.08em';
  statusStrip.style.textTransform = 'uppercase';

  const versionEl = document.createElement('div');
  versionEl.textContent = 'v0.0.0';
  versionEl.style.color = '#8c9ab5';

  const connectionEl = document.createElement('div');
  connectionEl.textContent = '● disconnected';
  connectionEl.style.color = '#ff6b6b';

  const fpsEl = document.createElement('div');
  fpsEl.textContent = '-- fps';
  fpsEl.style.color = '#8c9ab5';

  statusStrip.appendChild(versionEl);
  statusStrip.appendChild(connectionEl);
  statusStrip.appendChild(fpsEl);
  root.appendChild(statusStrip);
  container.appendChild(root);

  let health = 100;
  let feedbackTimeout: ReturnType<typeof setTimeout> | null = null;

  function setHealthColor(h: number): void {
    if (h <= 0) {
      barFill.style.background = COLOUR_DEAD;
      value.style.color = COLOUR_DEAD;
    } else if (h > HEALTH_OVERHEALTH) {
      barFill.style.background = COLOUR_OVERHEALTH;
      value.style.color = COLOUR_OVERHEALTH;
    } else if (h >= HEALTH_WOUND) {
      barFill.style.background = COLOUR_HEALTHY;
      value.style.color = COLOUR_HEALTHY;
    } else if (h > 0) {
      barFill.style.background = COLOUR_WOUND;
      value.style.color = COLOUR_WOUND;
    } else {
      barFill.style.background = COLOUR_CRITICAL;
      value.style.color = COLOUR_CRITICAL;
    }
  }

  function setBarWidth(h: number): void {
    // Scale the bar so 100 HP fills it; overhealth can exceed 100% width.
    const percent = Math.min(Math.max((h / HEALTH_OVERHEALTH) * 100, 0), 200);
    barFill.style.width = `${percent}%`;
  }

  function showFeedback(text: string, colour: string): void {
    if (feedbackTimeout) {
      clearTimeout(feedbackTimeout);
      feedbackTimeout = null;
    }
    feedback.textContent = text;
    feedback.style.color = colour;
    feedback.style.opacity = '1';
    feedback.style.transform = 'translateY(0) scale(1)';
    feedbackTimeout = setTimeout(() => {
      feedback.style.opacity = '0';
      feedback.style.transform = 'translateY(-6px) scale(0.9)';
      feedbackTimeout = null;
    }, 900);
  }

  return {
    setHealth(newHealth: number): void {
      health = newHealth;
      value.textContent = String(Math.trunc(health));
      setBarWidth(health);
      setHealthColor(health);
    },
    setVersion(version: string): void {
      versionEl.textContent = `v${version}`;
    },
    setConnectionState(connected: boolean, state?: string): void {
      if (connected) {
        connectionEl.textContent = '● connected';
        connectionEl.style.color = '#7ee3c7';
      } else {
        connectionEl.textContent = state ? `● ${state}` : '● disconnected';
        connectionEl.style.color = '#ff6b6b';
      }
    },
    setFps(fps: number): void {
      fpsEl.textContent = `${Math.round(fps)} fps`;
    },
    showKillFeedback(): void {
      showFeedback('KILL', COLOUR_CRITICAL);
    },
    showWoundFeedback(): void {
      showFeedback('HIT', COLOUR_WOUND);
    },
    destroy(): void {
      if (feedbackTimeout) {
        clearTimeout(feedbackTimeout);
      }
      root.remove();
    },
  };
}

export interface HealthHUD {
  setHealth(health: number): void;
  setVersion(version: string): void;
  setConnectionState(connected: boolean, state?: string): void;
  setFps(fps: number): void;
  showKillFeedback(): void;
  showWoundFeedback(): void;
  destroy(): void;
}

/** Creates a weapon selection indicator showing the currently selected weapon. */
export function createWeaponSelection(
  container: HTMLElement = document.body,
): WeaponSelectionUI {
  const root = document.createElement('div');
  root.style.position = 'absolute';
  root.style.top = '1rem';
  root.style.right = '1rem';
  root.style.pointerEvents = 'none';
  root.style.zIndex = '10';
  root.style.fontFamily = 'system-ui, -apple-system, "Segoe UI", sans-serif';
  root.style.textAlign = 'right';

  const label = document.createElement('div');
  label.textContent = 'WEAPON';
  label.style.fontSize = '0.75rem';
  label.style.textTransform = 'uppercase';
  label.style.letterSpacing = '0.18em';
  label.style.color = '#8c9ab5';
  label.style.marginBottom = '0.25rem';

  const value = document.createElement('div');
  value.textContent = 'railgun';
  value.style.fontSize = '1.5rem';
  value.style.fontWeight = '700';
  value.style.color = COLOUR_HEALTHY;
  value.style.textShadow = '0 0 10px rgba(0,0,0,0.6)';

  root.appendChild(label);
  root.appendChild(value);
  container.appendChild(root);

  let weaponId: WeaponId = 'railgun';

  return {
    setWeapon(newWeaponId: WeaponId): void {
      weaponId = newWeaponId;
      value.textContent = weaponId;
    },
    destroy(): void {
      root.remove();
    },
  };
}

export interface WeaponSelectionUI {
  setWeapon(weaponId: WeaponId): void;
  destroy(): void;
}

/** Creates a crosshair at the centre of the screen.
 *
 * Hit feedback (colour change to red) is shown only after server
 * confirmation via ShotResult. The crosshair never decides a hit itself.
 */
export function createCrosshair(
  container: HTMLElement = document.body,
): Crosshair {
  const size = 24;
  const thickness = 2;
  const gap = 6;

  const root = document.createElement('div');
  root.style.position = 'absolute';
  root.style.top = '50%';
  root.style.left = '50%';
  root.style.width = `${size}px`;
  root.style.height = `${size}px`;
  root.style.marginTop = `-${size / 2}px`;
  root.style.marginLeft = `-${size / 2}px`;
  root.style.pointerEvents = 'none';
  root.style.zIndex = '20';
  root.style.display = 'flex';
  root.style.alignItems = 'center';
  root.style.justifyContent = 'center';

  const makeArm = (): HTMLElement => {
    const arm = document.createElement('div');
    arm.style.position = 'absolute';
    arm.style.background = '#f2f5fa';
    return arm;
  };

  const topArm = makeArm();
  topArm.style.height = `${thickness}px`;
  topArm.style.width = `${gap}px`;
  topArm.style.top = '0';
  topArm.style.left = `calc(50% - ${gap / 2}px)`;

  const bottomArm = makeArm();
  bottomArm.style.height = `${thickness}px`;
  bottomArm.style.width = `${gap}px`;
  bottomArm.style.bottom = '0';
  bottomArm.style.left = `calc(50% - ${gap / 2}px)`;

  const leftArm = makeArm();
  leftArm.style.width = `${thickness}px`;
  leftArm.style.height = `${gap}px`;
  leftArm.style.top = `calc(50% - ${gap / 2}px)`;
  leftArm.style.left = '0';

  const rightArm = makeArm();
  rightArm.style.width = `${thickness}px`;
  rightArm.style.height = `${gap}px`;
  rightArm.style.top = `calc(50% - ${gap / 2}px)`;
  rightArm.style.right = '0';

  const centre = document.createElement('div');
  centre.style.position = 'absolute';
  centre.style.width = `${thickness}px`;
  centre.style.height = `${thickness}px`;
  centre.style.background = '#f2f5fa';
  centre.style.top = `calc(50% - ${thickness / 2}px)`;
  centre.style.left = `calc(50% - ${thickness / 2}px)`;

  root.appendChild(topArm);
  root.appendChild(bottomArm);
  root.appendChild(leftArm);
  root.appendChild(rightArm);
  root.appendChild(centre);
  container.appendChild(root);

  let hitTimeout: ReturnType<typeof setTimeout> | null = null;

  function setColour(colour: string): void {
    topArm.style.background = colour;
    bottomArm.style.background = colour;
    leftArm.style.background = colour;
    rightArm.style.background = colour;
    centre.style.background = colour;
  }

  return {
    showHit(confirmed: boolean): void {
      if (hitTimeout) {
        clearTimeout(hitTimeout);
      }
      setColour(confirmed ? '#ff6b6b' : '#f2f5fa');
      hitTimeout = setTimeout(() => {
        setColour('#f2f5fa');
        hitTimeout = null;
      }, 200);
    },
    destroy(): void {
      if (hitTimeout) {
        clearTimeout(hitTimeout);
      }
      root.remove();
    },
  };
}

export interface Crosshair {
  /** Show hit feedback. `confirmed` must be true only after server confirmation. */
  showHit(confirmed: boolean): void;
  destroy(): void;
}
