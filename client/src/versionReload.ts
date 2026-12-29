/** One-shot recovery for browsers running a stale client after a release. */

export const VERSION_RELOAD_KEY = 'slugger-version-reload-at';
export const VERSION_RELOAD_COOLDOWN_MS = 5 * 60 * 1000;

interface ReloadStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

interface ReloadLocation {
  href: string;
  replace(url: string): void;
}

export interface VersionReloadOptions {
  nowMs?: number;
  storage?: ReloadStorage;
  location?: ReloadLocation;
  cooldownMs?: number;
}

/** Returns true when the server rejected a client/server version mismatch. */
export function isVersionMismatch(message: string): boolean {
  const normalized = message.toLowerCase();
  return (
    normalized.includes('product_version_mismatch') ||
    normalized.includes('protocol_version_mismatch') ||
    normalized.includes('product version mismatch') ||
    normalized.includes('protocol version mismatch')
  );
}

/**
 * Reloads once with a cache-busting query parameter so a stale cached client
 * can fetch the current build. Returns false when a recent attempt was already
 * made (or browser storage/location is unavailable), allowing the caller to
 * show the normal error instead of entering a reload loop.
 */
export function attemptVersionReload(
  options: VersionReloadOptions = {},
): boolean {
  if (
    typeof window === 'undefined' &&
    (!options.storage || !options.location)
  ) {
    return false;
  }
  const nowMs = options.nowMs ?? Date.now();
  const cooldownMs = options.cooldownMs ?? VERSION_RELOAD_COOLDOWN_MS;
  const storage = options.storage ?? window.sessionStorage;
  const location = options.location ?? window.location;

  try {
    const previous = Number(storage.getItem(VERSION_RELOAD_KEY) ?? '0');
    if (
      Number.isFinite(previous) &&
      previous > 0 &&
      nowMs - previous < cooldownMs
    ) {
      return false;
    }
    storage.setItem(VERSION_RELOAD_KEY, String(nowMs));
  } catch {
    return false;
  }

  const url = new URL(location.href);
  url.searchParams.set('slugger_reload', String(nowMs));
  location.replace(url.toString());
  return true;
}
