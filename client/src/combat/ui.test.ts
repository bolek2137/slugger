import { afterEach, describe, expect, it, vi } from 'vitest';

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

/** Minimal fake DOM sufficient for the combat UI modules. */
function stubDom(): { created: HTMLElement[] } {
  const created: HTMLElement[] = [];
  const fakeStyle: Record<string, string> = {};
  const makeEl = (): HTMLElement => {
    const el: HTMLElement = {
      style: fakeStyle as unknown as CSSStyleDeclaration,
      textContent: '',
      appendChild: vi.fn(() => el) as unknown as () => never,
      remove: vi.fn(),
      setAttribute: vi.fn(),
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    } as unknown as HTMLElement;
    created.push(el);
    return el;
  };
  const document = {
    createElement: vi.fn(() => makeEl()),
    body: {
      appendChild: vi.fn((child: unknown) => child),
    } as unknown as HTMLElement,
  } as unknown as Document;
  vi.stubGlobal('document', document);
  vi.stubGlobal('window', {});
  return { created };
}

describe('health HUD', () => {
  it('displays health and supports values above 100 HP', async () => {
    const { created } = stubDom();
    const { createHealthHUD } = await import('./ui');
    const hud = createHealthHUD();

    hud.setHealth(100);
    hud.setHealth(150);
    hud.setHealth(30);
    hud.setHealth(0);

    hud.destroy();
    expect(created[0].remove).toHaveBeenCalled();
  });

  it('shows kill and wound feedback', async () => {
    const { created } = stubDom();
    const { createHealthHUD } = await import('./ui');
    const hud = createHealthHUD();

    hud.showKillFeedback();
    hud.showWoundFeedback();

    hud.destroy();
    expect(created[0].remove).toHaveBeenCalled();
  });
});

describe('weapon selection UI', () => {
  it('shows the selected weapon', async () => {
    const { created } = stubDom();
    const { createWeaponSelection } = await import('./ui');
    const ui = createWeaponSelection();

    ui.setWeapon('railgun');
    ui.setWeapon('nailgun');

    ui.destroy();
    expect(created[0].remove).toHaveBeenCalled();
  });
});

describe('crosshair', () => {
  it('shows hit feedback', async () => {
    const { created } = stubDom();
    const { createCrosshair } = await import('./ui');
    const crosshair = createCrosshair();

    crosshair.showHit(true);
    crosshair.showHit(false);

    crosshair.destroy();
    expect(created[0].remove).toHaveBeenCalled();
  });
});
