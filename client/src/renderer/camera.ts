import { DEFAULT_ARENA } from '../game/contract';
import type { CameraController, CameraState, Vec3 } from '../game/contract';
import { cameraForward } from './math';

export const DEFAULT_FOV_Y_RADIANS = (70 * Math.PI) / 180;
export const LOOK_SENSITIVITY = 0.0022;
export const CAMERA_DISTANCE = 8;
const MIN_PITCH = -1.35;
const MAX_PITCH = 1.35;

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
    position: { x: 0, y: 7, z: 12 },
    yaw: 0,
    pitch: -0.35,
    fovYRadians: DEFAULT_FOV_Y_RADIANS,
  };
  let hasTarget = false;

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
    update(target: Vec3 | null, deltaSeconds: number): CameraState {
      if (!target) {
        return state;
      }
      const cosPitch = Math.cos(state.pitch);
      const forwardX = Math.sin(state.yaw) * cosPitch;
      const forwardY = Math.sin(state.pitch);
      const forwardZ = -Math.cos(state.yaw) * cosPitch;
      const maxX = DEFAULT_ARENA.halfExtent - 0.5;
      const maxZ = DEFAULT_ARENA.halfExtent - 0.5;
      const desiredX = clamp(
        target.x - forwardX * CAMERA_DISTANCE,
        -maxX,
        maxX,
      );
      const desiredY = clamp(
        target.y - forwardY * CAMERA_DISTANCE,
        1,
        DEFAULT_ARENA.height - 0.5,
      );
      const desiredZ = clamp(
        target.z - forwardZ * CAMERA_DISTANCE,
        -maxZ,
        maxZ,
      );

      if (!hasTarget) {
        state.position.x = desiredX;
        state.position.y = desiredY;
        state.position.z = desiredZ;
        hasTarget = true;
        return state;
      }

      const safeDelta = Math.min(Math.max(deltaSeconds, 0), 0.1);
      const blend = 1 - Math.exp(-12 * safeDelta);
      state.position.x += (desiredX - state.position.x) * blend;
      state.position.y += (desiredY - state.position.y) * blend;
      state.position.z += (desiredZ - state.position.z) * blend;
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
