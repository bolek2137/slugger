import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import { readRootVersion } from './vite.config';

const tempDirs: string[] = [];

function makeVersionFile(content: string | null): string {
  const dir = mkdtempSync(join(tmpdir(), 'slugger-version-test-'));
  tempDirs.push(dir);
  const path = join(dir, 'VERSION');
  if (content !== null) {
    writeFileSync(path, content, 'utf8');
  }
  return path;
}

afterEach(() => {
  for (const dir of tempDirs.splice(0)) {
    rmSync(dir, { recursive: true, force: true });
  }
});

describe('readRootVersion', () => {
  it('reads and trims a valid root VERSION', () => {
    expect(readRootVersion(makeVersionFile('0.1.0\n'))).toBe('0.1.0');
  });

  it('fails clearly when VERSION is missing', () => {
    expect(() => readRootVersion(makeVersionFile(null))).toThrow(
      /Cannot read SLUGGER product version/,
    );
  });

  it('fails clearly when VERSION is invalid', () => {
    expect(() => readRootVersion(makeVersionFile('not-a-version\n'))).toThrow(
      /Invalid SLUGGER product version/,
    );
  });
});
