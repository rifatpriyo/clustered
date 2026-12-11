// Checks the contrast pairs the themes promise, straight from src/app.css,
// and that the native caption colours in Rust match the CSS tokens.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { THEMES, flipsBrightness } from './theme.svelte';

const css = readFileSync(new URL('../app.css', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const rust = readFileSync(new URL('../../src-tauri/src/appearance.rs', import.meta.url), 'utf8').replace(/\r\n/g, '\n');

function tokens(theme: string): Record<string, string> {
  const selector = theme === 'oriole' ? ":root,\n[data-theme='oriole'] {" : `[data-theme='${theme}'] {`;
  const start = css.indexOf(selector);
  expect(start, `block for ${theme}`).toBeGreaterThanOrEqual(0);
  const body = css.slice(start, css.indexOf('}', start));
  return Object.fromEntries([...body.matchAll(/--([\w-]+):\s*(#[0-9a-f]{6});/gi)].map(([, name, value]) => [name, value.toLowerCase()]));
}

function luminance(hex: string) {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const channel = parseInt(hex.slice(i, i + 2), 16) / 255;
    return channel <= 0.03928 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrast(a: string, b: string) {
  const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (light + 0.05) / (dark + 0.05);
}

const TEXT = 4.5;
const NON_TEXT = 3;
const surfaces = ['background', 'rail', 'card', 'accent', 'selected'];

// [foreground token, background tokens, minimum ratio]
const pairs: [string, string[], number][] = [
  ['foreground', surfaces, TEXT],
  ['muted-foreground', surfaces, TEXT],
  ['destructive', ['background', 'card'], TEXT],
  ['primary-foreground', ['primary'], TEXT],
  ['primary', ['background', 'rail', 'card', 'selected'], NON_TEXT], // marker, badge, checked switch
  ['ring', ['background', 'rail', 'card'], NON_TEXT], // focus outline
  ['input', ['background', 'card'], NON_TEXT], // switch-off outline
  ['muted-foreground', ['muted'], NON_TEXT], // switch-off thumb on its track
  ['selected-border', ['rail'], 1.4], // decorative ring around the selected tile
];

describe.each(THEMES)('%s theme', (theme) => {
  const t = tokens(theme);

  it('defines every token the components use', () => {
    for (const name of ['background', 'foreground', 'rail', 'card', 'popover', 'accent', 'secondary', 'selected', 'selected-border',
      'muted', 'muted-foreground', 'primary', 'primary-foreground', 'ring', 'input', 'border', 'destructive']) {
      expect(t[name], `--${name}`).toMatch(/^#[0-9a-f]{6}$/);
    }
    expect(t.ring).toBe(t.primary);
  });

  it.each(pairs)('%s meets its contrast minimum', (fg, backgrounds, minimum) => {
    for (const bg of backgrounds) {
      const ratio = contrast(t[fg], t[bg]);
      expect(ratio, `--${fg} on --${bg} = ${ratio.toFixed(2)}:1`).toBeGreaterThanOrEqual(minimum);
    }
  });

  it('matches the native caption colours in appearance.rs', () => {
    const name = theme[0].toUpperCase() + theme.slice(1);
    const block = rust.slice(rust.indexOf(`Self::${name} => Palette {`));
    const rgb = (field: string) => {
      const [, values] = block.match(new RegExp(`${field}: \\[([^\\]]+)\\]`))!;
      return '#' + values.split(',').map((v) => parseInt(v.trim(), 16).toString(16).padStart(2, '0')).join('');
    };
    expect(rgb('rail')).toBe(t.rail);
    expect(rgb('foreground')).toBe(t.foreground);
    expect(rgb('background')).toBe(t.background);
  });
});

// Small muted text (12 to 13 px) reaches 7:1 in Oriole and Paper.
describe.each(['oriole', 'paper'])('%s small text', (theme) => {
  it.each(['background', 'card'])('--muted-foreground reaches 7:1 on --%s', (bg) => {
    const t = tokens(theme);
    const ratio = contrast(t['muted-foreground'], t[bg]);
    expect(ratio, `${ratio.toFixed(2)}:1`).toBeGreaterThanOrEqual(7);
  });
});

describe('flipsBrightness', () => {
  it('crossfades only between Paper and a dark theme', () => {
    expect(flipsBrightness('oriole', 'paper')).toBe(true);
    expect(flipsBrightness('paper', 'midnight')).toBe(true);
    expect(flipsBrightness('oriole', 'graphite')).toBe(false);
    expect(flipsBrightness('paper', 'paper')).toBe(false);
  });

  it('never crossfades the first theme applied', () => {
    expect(flipsBrightness(undefined, 'paper')).toBe(false);
  });
});
