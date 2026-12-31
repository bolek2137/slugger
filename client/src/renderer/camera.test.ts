import { afterEach, describe, expect, it, vi } from 'vitest';
import { createCameraController, LOOK_SENSITIVITY } from './camera';
import { DEFAULT_ARENA } from '../game/contract';
import { CLIENT_CONFIG } from '../config';

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('camera controller', () => {
  it('tracks a target at eye level', () => {
    const document = {
      pointerLockElement: null as unknown,
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    };
    vi.stubGlobal('document', document);
    const canvas = {
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      requestPointerLock: vi.fn(),
    } as unknown as HTMLCanvasElement;

    const controller = createCameraController(canvas);
    const state = controller.update({ x: 0, y: 1, z: 0 }, 1 / 60);
    // Camera is at eye level (feet + EYE_HEIGHT), same X/Z as player.
    expect(state.position.y).toBeGreaterThan(1);
    expect(state.position.z).toBe(0);
    expect(Number.isFinite(state.position.x)).toBe(true);

    document.pointerLockElement = canvas;

    controller.destroy();
    expect(document.removeEventListener).toHaveBeenCalled();
  });

  it('follows target vertically during a jump', () => {
    const document = {
      pointerLockElement: null as unknown,
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    };
    vi.stubGlobal('document', document);
    const canvas = {
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      requestPointerLock: vi.fn(),
    } as unknown as HTMLCanvasElement;

    const controller = createCameraController(canvas);

    // Player at the 3.2 m jump apex. Camera is at eye level.
    const state = controller.update({ x: 0, y: 3.2, z: 0 }, 1 / 60);
    const { position } = state;
    // Camera is at jump apex + eye height.
    expect(position.y).toBeGreaterThan(3.2);
    expect(position.y).toBeLessThanOrEqual(DEFAULT_ARENA.height - 0.5);
    expect(Number.isFinite(position.x)).toBe(true);
    expect(Number.isFinite(position.z)).toBe(true);

    controller.destroy();
  });

  it('clamps X and Z to arena bounds', () => {
    const document = {
      pointerLockElement: null as unknown,
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    };
    vi.stubGlobal('document', document);
    const canvas = {
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      requestPointerLock: vi.fn(),
    } as unknown as HTMLCanvasElement;

    const controller = createCameraController(canvas);

    // Target far outside the arena — camera X/Z must be clamped.
    const state = controller.update({ x: 1000, y: 5, z: -1000 }, 1 / 60);
    const { position } = state;
    const maxExtent = DEFAULT_ARENA.halfExtent - 0.5;
    expect(position.x).toBeGreaterThanOrEqual(-maxExtent);
    expect(position.x).toBeLessThanOrEqual(maxExtent);
    expect(position.z).toBeGreaterThanOrEqual(-maxExtent);
    expect(position.z).toBeLessThanOrEqual(maxExtent);

    controller.destroy();
  });

  it('settles smoothly during landing without oscillation', () => {
    const document = {
      pointerLockElement: null as unknown,
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    };
    vi.stubGlobal('document', document);
    const canvas = {
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      requestPointerLock: vi.fn(),
    } as unknown as HTMLCanvasElement;

    const controller = createCameraController(canvas);

    // Start at apex, then descend to the floor over several frames.
    // Copy position values since update() returns the same state object.
    controller.update({ x: 0, y: 3.2, z: 0 }, 1 / 60);
    const midState = controller.update({ x: 0, y: 1.4, z: 0 }, 1 / 60);
    const mid = { ...midState.position };
    const landedState = controller.update({ x: 0, y: 1, z: 0 }, 1 / 60);
    const landed = { ...landedState.position };

    // Y should monotonically decrease (no overshoot/bounce).
    expect(landed.y).toBeLessThan(mid.y);
    expect(mid.y).toBeLessThan(4.4);
    expect(landed.y).toBeGreaterThanOrEqual(1);

    controller.destroy();
  });

  it('uses the configured look sensitivity for mouse movement', () => {
    const document = {
      pointerLockElement: null as unknown,
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    };
    vi.stubGlobal('document', document);
    const canvas = {
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      requestPointerLock: vi.fn(),
    } as unknown as HTMLCanvasElement;
    const controller = createCameraController(canvas);
    document.pointerLockElement = canvas;
    const mouseMove = document.addEventListener.mock.calls.find(
      ([eventName]) => eventName === 'mousemove',
    )?.[1] as (event: { movementX: number; movementY: number }) => void;

    mouseMove({ movementX: 100, movementY: 0 });

    expect(controller.state().yaw).toBeCloseTo(100 * LOOK_SENSITIVITY, 6);
    expect(LOOK_SENSITIVITY).toBe(CLIENT_CONFIG.camera.lookSensitivity);
    controller.destroy();
  });
});
