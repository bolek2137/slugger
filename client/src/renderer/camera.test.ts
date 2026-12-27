import { afterEach, describe, expect, it, vi } from 'vitest';
import { createCameraController } from './camera';
import { DEFAULT_ARENA } from '../game/contract';

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('camera controller', () => {
  it('tracks a target and supports mouse look without allocating state', () => {
    let mouseMove: ((event: MouseEvent) => void) | undefined;
    const document = {
      pointerLockElement: null as unknown,
      addEventListener: vi.fn(
        (type: string, callback: (event: MouseEvent) => void) => {
          if (type === 'mousemove') {
            mouseMove = callback;
          }
        },
      ),
      removeEventListener: vi.fn(),
    };
    vi.stubGlobal('document', document);
    const canvas = {
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      requestPointerLock: vi.fn(),
    } as unknown as HTMLCanvasElement;

    const controller = createCameraController(canvas);
    const first = controller.update({ x: 0, y: 1, z: 0 }, 1 / 60);
    expect(first.position.y).toBeGreaterThan(1);
    expect(first.position.z).toBeGreaterThan(0);
    expect(Number.isFinite(first.position.x)).toBe(true);

    document.pointerLockElement = canvas;
    mouseMove?.({ movementX: 100, movementY: -50 } as MouseEvent);
    const rotated = controller.state();
    expect(rotated.yaw).toBeGreaterThan(0);
    expect(rotated.pitch).toBeGreaterThan(-0.35);

    controller.destroy();
    expect(document.removeEventListener).toHaveBeenCalled();
  });

  it('follows target vertically during a 36m jump', () => {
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

    // Player at jump apex (36m). Camera is at default pitch (looking slightly down).
    const state = controller.update({ x: 0, y: 36, z: 0 }, 1 / 60);
    const { position } = state;
    // Camera should be near the player height (plus/minus offset based on pitch).
    expect(position.y).toBeGreaterThan(30);
    expect(position.y).toBeLessThanOrEqual(DEFAULT_ARENA.height - 0.5);
    expect(Number.isFinite(position.x)).toBe(true);
    expect(Number.isFinite(position.z)).toBe(true);

    controller.destroy();
  });

  it('does not clip above the arena ceiling', () => {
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

    // Target far above the arena — camera Y must be clamped.
    const state = controller.update({ x: 0, y: 1000, z: 0 }, 1 / 60);
    const { position } = state;
    expect(position.y).toBeLessThanOrEqual(DEFAULT_ARENA.height - 0.5);
    expect(position.y).toBeGreaterThanOrEqual(1);

    controller.destroy();
  });

  it('does not clip beyond the arena walls on X and Z', () => {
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
    controller.update({ x: 0, y: 36, z: 0 }, 1 / 60);
    const midState = controller.update({ x: 0, y: 18, z: 0 }, 1 / 60);
    const mid = { ...midState.position };
    const landedState = controller.update({ x: 0, y: 1, z: 0 }, 1 / 60);
    const landed = { ...landedState.position };

    // Y should monotonically decrease (no overshoot/bounce).
    expect(landed.y).toBeLessThan(mid.y);
    expect(mid.y).toBeLessThan(36);
    expect(landed.y).toBeGreaterThanOrEqual(1);

    controller.destroy();
  });
});
