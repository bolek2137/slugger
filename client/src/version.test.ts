import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { assertValidVersion, productVersion, validateVersion } from './version';

const ROOT_VERSION = fileURLToPath(new URL('../../VERSION', import.meta.url));

describe('validateVersion', () => {
  it('accepts MAJOR.MINOR.PATCH strings', () => {
    for (const value of ['0.1.0', '1.2.3', '10.20.30', '0.0.0']) {
      expect(validateVersion(value)).toBe(true);
    }
  });

  it('rejects malformed, prerelease and whitespace-padded versions', () => {
    for (const value of [
      '',
      '0.1',
      '0.1.0.1',
      'v0.1.0',
      '0.1.0-rc.1',
      '0.1.0 ',
      ' 0.1.0',
      'a.b.c',
    ]) {
      expect(validateVersion(value)).toBe(false);
    }
  });
});

describe('productVersion', () => {
  it('reports the exact version from root VERSION', () => {
    const rootVersion = readFileSync(ROOT_VERSION, 'utf8').trim();
    expect(validateVersion(rootVersion)).toBe(true);
    expect(productVersion()).toBe(rootVersion);
  });

  it('throws a clear error for an invalid injected value', () => {
    expect(() => assertValidVersion('invalid', 'test')).toThrow(
      /Invalid SLUGGER product version/,
    );
  });
});
