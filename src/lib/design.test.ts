// Guards the mechanical design rules in docs/DESIGN.md across the shell's source.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const root = fileURLToPath(new URL('../', import.meta.url));

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return sources(path);
    return /\.(svelte|ts)$/.test(name) && !/\.test\.ts$/.test(name) ? [path] : [];
  });
}

const files = [...sources(root), join(root, 'app.css')];

const rules: [string, RegExp][] = [
  ['transition-all', /transition-all/],
  ['transition: all', /transition:\s*all\b/],
  ['ease-in (use ease-out)', /ease-in(?!-out)/],
  ['scale(0)', /scale\(0\)/],
  ['scale-0', /\bscale-0(?![\d.])/],
  ['animate-spin (use ProgressRing)', /animate-spin/],
  ['cursor: pointer (buttons use the arrow)', /cursor:\s*pointer/],
  ['backdrop-filter (no glass)', /backdrop-filter/],
  ['ui/spinner (use ProgressRing)', /ui\/spinner/],
];

describe('design rules', () => {
  it('scans the shell source', () => {
    expect(files.length).toBeGreaterThan(20);
  });

  it.each(rules)('nothing uses %s', (_, pattern) => {
    const hits = files.flatMap((file) =>
      readFileSync(file, 'utf8')
        .split(/\r?\n/)
        .flatMap((line, index) => (pattern.test(line) ? [`${relative(root, file)}:${index + 1}: ${line.trim()}`] : [])),
    );
    expect(hits).toEqual([]);
  });
});
