import { describe, expect, it } from 'vitest';
import css from '../theme.css?raw';

const TEXT: [string, string[]][] = [
  ['strong', ['page', 'side', 'card', 'row', 'raised', 'raised-hover', 'selected']],
  ['muted', ['page', 'side', 'card', 'row', 'raised', 'selected']],
  ['success', ['card', 'row']],
  ['warning', ['card', 'row']],
  ['danger', ['page', 'card', 'row']],
  ['on-primary', ['primary', 'primary-hover']],
  ['on-active', ['active']],
  ['on-nav', ['nav']],
  ['nav-count', ['nav']],
  ['on-disc', ['lime-disc']],
  ['on-danger-fill', ['danger-fill']],
  ['on-mark', ['mark']],
  ['focus', ['page', 'card', 'row']],
  ['on-category', ['edit', 'organize', 'to-pdf', 'from-pdf', 'optimize', 'password']],
  ['strong', ['lime', 'pink', 'pink-field', 'periwinkle']],
  ['muted', ['lime', 'pink']],
];

const LINES: [string, string[]][] = [
  ['control', ['page', 'side', 'card', 'row']],
  ['focus', ['page', 'side', 'card', 'row', 'raised']],
  ['mark', ['paper']],
];

/** Reasons for raw hex colours kept in .svelte files outside theme.css. */
const ALLOWED_HEX: Record<string, Record<string, string>> = {
  'components/SignatureMaker.svelte': {
    '#000000': 'PDF ink option',
    '#1b3fa8': 'PDF ink option',
  },
  'components/SignaturePad.svelte': {
    '#5f6368': 'Draw hint on white signature paper',
  },
  'components/NoteLayer.svelte': {
    '#ffffffd9': 'Translucent white note input over PDF page',
    '#000': 'Caret colour on white note input',
  },
  'components/CropFrame.svelte': {
    '#000000a6': 'Dark crop shade in both themes',
  },
  'tools/Edit.svelte': {
    '#ffd60a': 'PDF highlighter ink',
    '#d92d20': 'PDF pen/shape ink',
  },
  'tools/Watermark.svelte': {
    '#808080': 'PDF watermark ink',
  },
};

function parseBlock(selector: RegExp): Record<string, string> {
  const match = css.match(selector);
  if (!match?.[1]) throw new Error(`Missing CSS block for ${selector}`);
  const vars: Record<string, string> = {};
  for (const [, name, value] of match[1].matchAll(/--([a-z0-9-]+)\s*:\s*([^;]+);/gi)) {
    if (name && value) vars[name] = value.trim();
  }
  return vars;
}

function luminance(hex: string): number {
  const clean = hex.replace('#', '');
  const parts =
    clean.length === 3
      ? clean.split('').map((ch) => parseInt(ch + ch, 16))
      : [clean.slice(0, 2), clean.slice(2, 4), clean.slice(4, 6)].map((p) => parseInt(p, 16));
  const [r, g, b] = parts.map((c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
}

function contrast(fg: string, bg: string): number {
  const a = luminance(fg);
  const b = luminance(bg);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

function getHex(vars: Record<string, string>, name: string, theme: string): string {
  const value = vars[name];
  if (!value) throw new Error(`Missing --${name} in ${theme} theme`);
  if (!/^#[0-9a-f]{6}$/i.test(value)) {
    throw new Error(`Expected 6-digit hex for --${name} in ${theme}, got ${value}`);
  }
  return value;
}

describe('theme.css contrast', () => {
  const light = parseBlock(/:root\s*\{([\s\S]*?)\}/);
  const dark = { ...light, ...parseBlock(/:root\[data-theme='dark'\]\s*\{([\s\S]*?)\}/) };
  const themes = [
    ['light', light],
    ['dark', dark],
  ] as const;

  for (const [themeName, vars] of themes) {
    it(`${themeName} text pairs meet 4.5:1`, () => {
      for (const [fg, bgs] of TEXT) {
        const fgHex = getHex(vars, fg, themeName);
        for (const bg of bgs) {
          const bgHex = getHex(vars, bg, themeName);
          expect(contrast(fgHex, bgHex), `${themeName}: --${fg} on --${bg}`).toBeGreaterThanOrEqual(4.5);
        }
      }
    });

    it(`${themeName} line pairs meet 3:1`, () => {
      for (const [fg, bgs] of LINES) {
        const fgHex = getHex(vars, fg, themeName);
        for (const bg of bgs) {
          const bgHex = getHex(vars, bg, themeName);
          expect(contrast(fgHex, bgHex), `${themeName}: --${fg} on --${bg}`).toBeGreaterThanOrEqual(3);
        }
      }
    });
  }
});

describe('svelte hex colours', () => {
  const files = import.meta.glob<string>('../**/*.svelte', {
    query: '?raw',
    import: 'default',
    eager: true,
  });

  it('contains no raw hex colours outside the allowlist', () => {
    const entries = Object.entries(files);
    expect(entries.length).toBeGreaterThan(20);
    for (const [path, source] of entries) {
      const rel = path.replace(/^\.\.\//, '');
      const allowed = ALLOWED_HEX[rel] ?? {};
      const found = source.match(/#[0-9a-fA-F]{3,8}\b/g) ?? [];
      for (const hex of found) {
        expect(allowed[hex.toLowerCase()], `${rel} has unallowed hex ${hex}`).toBeTruthy();
      }
    }
  });
});
