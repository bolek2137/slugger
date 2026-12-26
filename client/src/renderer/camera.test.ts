import { afterEach, describe, expect, it, vi } from 'vitest';
import { createCameraController } from './camera';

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
});
