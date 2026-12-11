// The app's name has one source per side, and the old name (Messaging) only
// survives where moving people over from it needs it.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { APP_NAME } from './brand';

const root = fileURLToPath(new URL('../..', import.meta.url));
const read = (path: string) => readFileSync(join(root, path), 'utf8').replace(/\r\n/g, '\n');

describe('brand', () => {
  it('names the app as tauri.conf.json does', () => {
    expect(APP_NAME).toBe(JSON.parse(read('src-tauri/tauri.conf.json')).productName);
  });
});

const OLD_NAME = /Messaging|MESSAGING|desktop-messaging|messaging\.png|__messaging/;

// Each allowed hit: the file it may appear in and the line it may appear on.
const ALLOWED: [file: RegExp, line: RegExp][] = [
  // A module of the windows and windows-sys crates, not the app's name.
  [/\.rs$/, /^[^"]*\bWindowsAndMessaging\b/],
  // Moving data, startup and notification registrations over from Messaging.
  [/^src-tauri\/src\/migrate\.rs$/, /./],
  // The old trace switch, still accepted for this release.
  [/^src-tauri\/src\/trace\.rs$/, /MESSAGING_DEBUG_LINKS/],
  // The old theme cache key, read once and removed.
  [/^src\/lib\/theme\.svelte\.ts$/, /'messaging\.theme'|Messaging used before/],
  // "Formerly Messaging" in the About card.
  [/^src\/lib\/components\/settings\/Settings\.svelte$/, /Formerly Messaging/],
];

function files(path: string): string[] {
  const full = join(root, path);
  if (!statSync(full).isDirectory()) return [path];
  return readdirSync(full).flatMap((name) => files(join(path, name)));
}

describe('old name', () => {
  it('appears only where the move from Messaging needs it', () => {
    const scanned = ['src', 'src-tauri/src', 'index.html', 'src-tauri/tauri.conf.json']
      .flatMap(files)
      .map((path) => relative(root, join(root, path)).replace(/\\/g, '/'))
      .filter((path) => path !== 'src/lib/brand.test.ts');
    expect(scanned.length).toBeGreaterThan(20);
    const stragglers = scanned.flatMap((path) =>
      read(path)
        .split('\n')
        .map((line, index) => ({ line, at: `${path}:${index + 1}` }))
        .filter(({ line }) => OLD_NAME.test(line))
        .filter(({ line }) => !ALLOWED.some(([file, allowed]) => file.test(path) && allowed.test(line)))
        .map(({ line, at }) => `${at}: ${line.trim()}`),
    );
    expect(stragglers).toEqual([]);
  });
});
