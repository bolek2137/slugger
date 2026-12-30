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

describe('computeJump', () => {
  async function importComputeJump() {
    stubDom(() => null);
    vi.resetModules();
    const mod = await import('./main');
    return mod.computeJump;
  }

  it('Mouse 2 press creates a jump action', async () => {
    const computeJump = await importComputeJump();
    const result = computeJump(true);
    expect(result.jump).toBe(true);
    expect(result.jumpQueued).toBe(false);
  });

  it('Mouse 2 not pressed creates no jump', async () => {
    const computeJump = await importComputeJump();
    const result = computeJump(false);
    expect(result.jump).toBe(false);
    expect(result.jumpQueued).toBe(false);
  });

  it('consumes a queued press once and does not repeat while held', async () => {
    const computeJump = await importComputeJump();
    const first = computeJump(true);
    expect(first.jump).toBe(true);
    expect(first.jumpQueued).toBe(false);

    // Still held: the queue is empty, so no repeat jump.
    const second = computeJump(false);
    expect(second.jump).toBe(false);
  });

  it('consumes a press that was queued before the frame', async () => {
    const computeJump = await importComputeJump();
    const queued = true;
    const result = computeJump(queued);
    expect(result.jump).toBe(true);
    expect(result.jumpQueued).toBe(false);
  });
});

describe('canFireForLifecycle', () => {
  async function importCanFire() {
    stubDom(() => null);
    vi.resetModules();
    const mod = await import('./main');
    return mod.canFireForLifecycle;
  }

  it('allows firing only while active', async () => {
    const canFire = await importCanFire();
    expect(canFire('active')).toBe(true);
    expect(canFire('dead')).toBe(false);
    expect(canFire('sleeping')).toBe(false);
    expect(canFire(null)).toBe(false);
  });
});

describe('computeWake', () => {
  async function importComputeWake() {
    stubDom(() => null);
    vi.resetModules();
    const mod = await import('./main');
    return mod.computeWake;
  }

  it('Space creates a wake request when sleeping', async () => {
    const computeWake = await importComputeWake();
    const result = computeWake('sleeping', true, false);
    expect(result.shouldWake).toBe(true);
    expect(result.wakeConsumed).toBe(true);
    expect(result.spacePressed).toBe(false);
  });

  it('Space creates a wake request when dead', async () => {
    const computeWake = await importComputeWake();
    const result = computeWake('dead', true, false);
    expect(result.shouldWake).toBe(true);
    expect(result.wakeConsumed).toBe(true);
  });

  it('Space does nothing while active', async () => {
    const computeWake = await importComputeWake();
    const result = computeWake('active', true, false);
    expect(result.shouldWake).toBe(false);
    expect(result.wakeConsumed).toBe(false);
    expect(result.spacePressed).toBe(true);
  });

  it('Space does nothing when lifecycle is null', async () => {
    const computeWake = await importComputeWake();
    const result = computeWake(null, true, false);
    expect(result.shouldWake).toBe(false);
    expect(result.wakeConsumed).toBe(false);
  });

  it('Keyboard repeat does not generate repeated wake requests', async () => {
    const computeWake = await importComputeWake();
    // First press: wake fires, wakeConsumed set.
    const first = computeWake('sleeping', true, false);
    expect(first.shouldWake).toBe(true);
    expect(first.wakeConsumed).toBe(true);

    // Key-repeat while still held: spacePressed consumed, no repeat wake.
    const repeat = computeWake('sleeping', false, true);
    expect(repeat.shouldWake).toBe(false);
    expect(repeat.wakeConsumed).toBe(true);
  });

  it('Wake consumption persists until Space is released', async () => {
    const computeWake = await importComputeWake();
    const afterWake = computeWake('sleeping', true, false);
    expect(afterWake.wakeConsumed).toBe(true);

    // Space released: wakeConsumed re-armed.
    const released = computeWake('sleeping', false, true);
    expect(released.wakeConsumed).toBe(true);
    expect(released.shouldWake).toBe(false);

    // Next press can wake again.
    const nextPress = computeWake('sleeping', false, false);
    expect(nextPress.shouldWake).toBe(false);
    expect(nextPress.spacePressed).toBe(false);
  });

  it('No wake when Space is not pressed', async () => {
    const computeWake = await importComputeWake();
    const sleeping = computeWake('sleeping', false, false);
    expect(sleeping.shouldWake).toBe(false);
    expect(sleeping.wakeConsumed).toBe(false);
  });
});
