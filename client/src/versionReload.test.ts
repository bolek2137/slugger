import { describe, expect, it, vi } from 'vitest';
import {
  attemptVersionReload,
  isVersionMismatch,
  VERSION_RELOAD_KEY,
} from './versionReload';

class MemoryStorage {
  private readonly values = new Map<string, string>();

  getItem(key: string): string | null {
    return this.values.get(key) ?? null;
  }

  setItem(key: string, value: string): void {
    this.values.set(key, value);
  }
}

function fakeLocation(href = 'https://blaze.pl/slugger/') {
  return {
    href,
    replace: vi.fn(),
  };
}

describe('version mismatch recovery', () => {
  it('recognizes product and protocol mismatch messages', () => {
    expect(
      isVersionMismatch('product_version_mismatch: server is 0.32.0'),
    ).toBe(true);
    expect(
      isVersionMismatch('product version mismatch: server is 0.32.0'),
    ).toBe(true);
    expect(isVersionMismatch('protocol_version_mismatch: server is 4')).toBe(
      true,
    );
    expect(isVersionMismatch('connection refused')).toBe(false);
  });

  it('reloads once with a cache-busting query and preserves server override', () => {
    const storage = new MemoryStorage();
    const location = fakeLocation(
      'https://blaze.pl/slugger/?server=wss%3A%2F%2Fblaze.pl%3A10003',
    );

    expect(attemptVersionReload({ nowMs: 1000, storage, location })).toBe(true);
    expect(storage.getItem(VERSION_RELOAD_KEY)).toBe('1000');
    expect(location.replace).toHaveBeenCalledTimes(1);

    const target = new URL(location.replace.mock.calls[0][0]);
    expect(target.searchParams.get('server')).toBe('wss://blaze.pl:10003');
    expect(target.searchParams.get('slugger_reload')).toBe('1000');
  });

  it('does not reload again during the cooldown', () => {
    const storage = new MemoryStorage();
    const location = fakeLocation();
    storage.setItem(VERSION_RELOAD_KEY, '1000');

    expect(attemptVersionReload({ nowMs: 2000, storage, location })).toBe(
      false,
    );
    expect(location.replace).not.toHaveBeenCalled();
  });

  it('allows a later reload after the cooldown', () => {
    const storage = new MemoryStorage();
    const location = fakeLocation();
    storage.setItem(VERSION_RELOAD_KEY, '1000');

    expect(
      attemptVersionReload({
        nowMs: 1000 + 5 * 60 * 1000,
        storage,
        location,
      }),
    ).toBe(true);
    expect(location.replace).toHaveBeenCalledTimes(1);
  });

  it('shows the normal error instead of looping when storage fails', () => {
    const location = fakeLocation();
    const storage = {
      getItem(): string | null {
        throw new Error('storage disabled');
      },
      setItem(): void {
        throw new Error('storage disabled');
      },
    };

    expect(attemptVersionReload({ storage, location })).toBe(false);
    expect(location.replace).not.toHaveBeenCalled();
  });
});
