import type { Compression } from './engine';
import { UNITS, type Unit } from './format';

/** From the smallest result to the largest, then a size to aim for. */
export const MODES = [
  ['hyper', 'Hyper'],
  ['small', 'Small'],
  ['medium', 'Medium'],
  ['lossless', 'Lossless'],
  ['target', 'Target size'],
] as const;
export type Mode = (typeof MODES)[number][0];

const UNTOUCHED = 'Text, fonts, charts and logos stay the same.';
export const HINTS: Record<Mode, string> = {
  hyper: `The smallest file, for documents that are mostly text. Scans and photos get blurry, and small text in scans can become unreadable. ${UNTOUCHED}`,
  small: `Much smaller. Scans and photos lose fine detail but stay readable. ${UNTOUCHED}`,
  medium: `Smaller, and scans and photos look nearly like the original. ${UNTOUCHED}`,
  lossless: 'Packs the file tighter. Every page stays exactly the same, so the saving is often small.',
  target: `Lowers the quality of scans and photos only as much as needed. ${UNTOUCHED}`,
};

export interface Choice {
  mode: Mode;
  amount: number | null;
  unit: Unit;
}

/** `null` if the target size is missing. */
export function compressionOf({ mode, amount, unit }: Choice): Compression | null {
  if (mode !== 'target') return mode;
  if (amount === null || !(amount > 0)) return null;
  return { limit: Math.floor(amount * UNITS[unit]) };
}
