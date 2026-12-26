import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { defineConfig, type Plugin } from 'vite';
import { validateVersion, VERSION_PATTERN } from './src/version.ts';

export const ROOT_VERSION_PATH = fileURLToPath(
  new URL('../VERSION', import.meta.url),
);

/** Reads and validates root VERSION; throws a clear error on missing or invalid content. */
export function readRootVersion(path: string = ROOT_VERSION_PATH): string {
  let raw: string;
  try {
    raw = readFileSync(path, 'utf8').trim();
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    throw new Error(
      `Cannot read SLUGGER product version from ${path}: ${reason}`,
      {
        cause: error,
      },
    );
  }
  if (!validateVersion(raw)) {
    throw new Error(
      `Invalid SLUGGER product version in ${path}: expected ${String(VERSION_PATTERN)}, got ${JSON.stringify(raw)}`,
    );
  }
  return raw;
}

const version = readRootVersion();

/** Mirrors the injected version into HTML so built/dev pages display it without JS. */
function injectVersionIntoHtml(productVersion: string): Plugin {
  return {
    name: 'slugger:version-html',
    transformIndexHtml: {
      order: 'pre',
      handler(html: string): string {
        return html.replaceAll('__SLUGGER_VERSION_DISPLAY__', productVersion);
      },
    },
  };
}

export default defineConfig({
  define: {
    __SLUGGER_VERSION__: JSON.stringify(version),
  },
  plugins: [injectVersionIntoHtml(version)],
});
