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
