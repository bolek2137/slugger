export const VERSION_PATTERN = /^\d+\.\d+\.\d+$/;

/** Validates a root VERSION string (MAJOR.MINOR.PATCH). */
export function validateVersion(value: string): boolean {
  return typeof value === 'string' && VERSION_PATTERN.test(value);
}

export function assertValidVersion(value: unknown, source: string): string {
  if (typeof value !== 'string' || !validateVersion(value)) {
    throw new Error(
      `Invalid SLUGGER product version from ${source}: expected major.minor.patch (${String(VERSION_PATTERN)}), got ${JSON.stringify(value)}`,
    );
  }
  return value;
}

/** Returns the single product version injected from root VERSION at build/dev time. */
export function productVersion(): string {
  return assertValidVersion(
    __SLUGGER_VERSION__,
    'Vite define __SLUGGER_VERSION__',
  );
}
