import { DEFAULT_ARENA } from '../game/contract';
import type { CameraController, CameraState, Vec3 } from '../game/contract';
import { CLIENT_CONFIG } from '../config';
import { cameraForward } from '../game/firing';

export const DEFAULT_FOV_Y_RADIANS =
  (CLIENT_CONFIG.camera.fovYDegrees * Math.PI) / 180;
export const LOOK_SENSITIVITY = CLIENT_CONFIG.camera.lookSensitivity;
// Eye level height above the player's feet (first-person eye level).
export const EYE_HEIGHT = CLIENT_CONFIG.camera.eyeHeightM;
const MIN_PITCH = CLIENT_CONFIG.camera.minPitchRadians;
const MAX_PITCH = CLIENT_CONFIG.camera.maxPitchRadians;

function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), max);
}

function wrapAngle(angle: number): number {
  if (angle > Math.PI) {
    return angle - Math.PI * 2;
  }
  if (angle < -Math.PI) {
    return angle + Math.PI * 2;
  }
  return angle;
}

/** Creates the mouse-look camera used by the Phase 1 arena. */
export function createCameraController(
  canvas: HTMLCanvasElement,
): CameraController {
  const state: CameraState = {
    position: { x: 0, y: EYE_HEIGHT, z: 0 },
    yaw: 0,
    pitch: 0,
    fovYRadians: DEFAULT_FOV_Y_RADIANS,
  };

  const onMouseMove = (event: MouseEvent): void => {
    if (document.pointerLockElement !== canvas) {
      return;
    }
    state.yaw = wrapAngle(state.yaw + event.movementX * LOOK_SENSITIVITY);
    state.pitch = clamp(
      state.pitch - event.movementY * LOOK_SENSITIVITY,
      MIN_PITCH,
      MAX_PITCH,
    );
  };
  const requestLock = (): void => {
    if (typeof canvas.requestPointerLock === 'function') {
      canvas.requestPointerLock();
    }
  };

  canvas.addEventListener('click', requestLock);
  document.addEventListener('mousemove', onMouseMove);

  return {
    update(target: Vec3 | null): CameraState {
      if (!target) {
        return state;
      }
      // First-person camera: position at eye level, look in aim direction.
      // X/Z clamped to arena bounds so the camera never leaves the arena.
      const maxExtent =
        DEFAULT_ARENA.halfExtent - CLIENT_CONFIG.camera.arenaEdgeMarginM;
      state.position.x = clamp(target.x, -maxExtent, maxExtent);
      state.position.y = target.y + EYE_HEIGHT;
      state.position.z = clamp(target.z, -maxExtent, maxExtent);
      return state;
    },
    state(): CameraState {
      return state;
    },
    destroy(): void {
      canvas.removeEventListener('click', requestLock);
      document.removeEventListener('mousemove', onMouseMove);
    },
  };
}

export { cameraForward };
