import { afterEach, describe, expect, it, vi } from 'vitest';
import { productVersion } from './version';

class FakeCanvas {
  constructor(
    private readonly getContextResult: () => unknown,
    public readonly addEventListener = vi.fn(),
  ) {}

  getContext(): unknown {
    return this.getContextResult();
  }
}

interface FakeDom {
  versionElement: { textContent: string };
  errorElement: { textContent: string; hidden: boolean };
  fakeWindow: {
    __SLUGGER_VERSION__?: string;
    __SLUGGER_WEBGL2_ERROR__?: string;
  };
}

function stubDom(getContextResult: () => unknown): FakeDom {
  const versionElement = { textContent: '' };
  const errorElement = { textContent: '', hidden: true };
  const fakeWindow: FakeDom['fakeWindow'] = {};
  const canvas = new FakeCanvas(getContextResult);

  vi.stubGlobal('HTMLCanvasElement', FakeCanvas);
  vi.stubGlobal('window', fakeWindow);
  vi.stubGlobal('document', {
    getElementById(id: string): unknown {
      if (id === 'version') return versionElement;
      if (id === 'error') return errorElement;
      if (id === 'scene') return canvas;
      return null;
    },
  });

  return { versionElement, errorElement, fakeWindow };
}

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

describe('client bootstrap diagnostics', () => {
  it('reports version and a visible error when WebGL 2 is unavailable', async () => {
    const dom = stubDom(() => null);
    vi.resetModules();
    await import('./main');

    expect(dom.fakeWindow.__SLUGGER_VERSION__).toBe(productVersion());
    expect(dom.versionElement.textContent).toBe(productVersion());
    expect(dom.errorElement.hidden).toBe(false);
    expect(dom.errorElement.textContent).toContain('WebGL 2');
    expect(dom.fakeWindow.__SLUGGER_WEBGL2_ERROR__).toBe(
      dom.errorElement.textContent,
    );
  });

  it('reports a visible error when getContext throws', async () => {
    const dom = stubDom(() => {
      throw new Error('getContext blocked');
    });
    vi.resetModules();
    await import('./main');

    expect(dom.errorElement.hidden).toBe(false);
    expect(dom.errorElement.textContent).toContain('getContext blocked');
    expect(dom.fakeWindow.__SLUGGER_WEBGL2_ERROR__).toBe(
      dom.errorElement.textContent,
    );
  });
});

describe('computeJumpWake', () => {
  async function importComputeJumpWake() {
    stubDom(() => null);
    vi.resetModules();
    const mod = await import('./main');
    return mod.computeJumpWake;
  }

  it('SPACE triggers jump when active and not wake-consumed', async () => {
    const computeJumpWake = await importComputeJumpWake();
    const result = computeJumpWake('active', true, false);
    expect(result.jump).toBe(true);
    expect(result.shouldWake).toBe(false);
    expect(result.spacePressed).toBe(false);
    expect(result.wakeConsumed).toBe(false);
  });

  it('SPACE does not jump when wake is consumed (after respawn)', async () => {
    const computeJumpWake = await importComputeJumpWake();
    // Wake consumed: jump suppressed, spacePressed stays true (key still held).
    const result = computeJumpWake('active', true, true);
    expect(result.jump).toBe(false);
    expect(result.shouldWake).toBe(false);
    expect(result.spacePressed).toBe(true);
    expect(result.wakeConsumed).toBe(true);
  });

  it('SPACE triggers wake when sleeping and not wake-consumed', async () => {
    const computeJumpWake = await importComputeJumpWake();
    const result = computeJumpWake('sleeping', true, false);
    expect(result.jump).toBe(false);
    expect(result.shouldWake).toBe(true);
    expect(result.spacePressed).toBe(false);
    expect(result.wakeConsumed).toBe(true);
  });

  it('SPACE does not wake when wake is already consumed', async () => {
    const computeJumpWake = await importComputeJumpWake();
    const result = computeJumpWake('sleeping', true, true);
    expect(result.jump).toBe(false);
    expect(result.shouldWake).toBe(false);
    expect(result.spacePressed).toBe(true);
    expect(result.wakeConsumed).toBe(true);
  });

  it('Holding SPACE does not repeat jumps (spacePressed consumed on first press)', async () => {
    const computeJumpWake = await importComputeJumpWake();
    // First press: jump fires, spacePressed consumed.
    const first = computeJumpWake('active', true, false);
    expect(first.jump).toBe(true);
    expect(first.spacePressed).toBe(false);

    // Subsequent frame while still holding: spacePressed is false, no jump.
    const second = computeJumpWake('active', false, false);
    expect(second.jump).toBe(false);
    expect(second.shouldWake).toBe(false);
  });

  it('Wake consumption persists until SPACE is released (handled by setKey)', async () => {
    const computeJumpWake = await importComputeJumpWake();
    // After wake, wakeConsumed is true.
    const afterWake = computeJumpWake('sleeping', true, false);
    expect(afterWake.wakeConsumed).toBe(true);

    // computeJumpWake preserves wakeConsumed when no new jump/wake fires.
    const preserved = computeJumpWake('active', false, true);
    expect(preserved.wakeConsumed).toBe(true);
    expect(preserved.jump).toBe(false);
    expect(preserved.shouldWake).toBe(false);
  });

  it('No jump or wake when player is dead', async () => {
    const computeJumpWake = await importComputeJumpWake();
    const result = computeJumpWake('dead', true, false);
    expect(result.jump).toBe(false);
    expect(result.shouldWake).toBe(false);
    expect(result.spacePressed).toBe(true);
    expect(result.wakeConsumed).toBe(false);
  });

  it('No jump or wake when lifecycle is null', async () => {
    const computeJumpWake = await importComputeJumpWake();
    const result = computeJumpWake(null, true, false);
    expect(result.jump).toBe(false);
    expect(result.shouldWake).toBe(false);
    expect(result.spacePressed).toBe(true);
    expect(result.wakeConsumed).toBe(false);
  });

  it('No action when SPACE is not pressed', async () => {
    const computeJumpWake = await importComputeJumpWake();
    const active = computeJumpWake('active', false, false);
    expect(active.jump).toBe(false);
    expect(active.shouldWake).toBe(false);
    expect(active.spacePressed).toBe(false);

    const sleeping = computeJumpWake('sleeping', false, false);
    expect(sleeping.jump).toBe(false);
    expect(sleeping.shouldWake).toBe(false);
    expect(sleeping.spacePressed).toBe(false);
  });
});
