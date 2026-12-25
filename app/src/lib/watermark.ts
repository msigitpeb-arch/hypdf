import type { Change, Rgb } from './engine';

export const TEXTS = [
  ['DRAFT', 'DRAFT'],
  ['CONFIDENTIAL', 'CONFIDENTIAL'],
  ['COPY', 'COPY'],
  ['SAMPLE', 'SAMPLE'],
  ['custom', 'Custom'],
] as const;

/** Relative to the largest size that fits on the page. */
export const SIZES = { small: 0.4, medium: 0.65, large: 0.95 };
export const STRENGTHS = { light: 0.12, medium: 0.25, strong: 0.45 };

export const INKS: [string, string][] = [
  ['Grey', '#808080'],
  ['Red', '#d92d20'],
  ['Blue', '#1f6feb'],
];

export interface Watermark {
  text: string;
  diagonal: boolean;
  size: keyof typeof SIZES;
  strength: keyof typeof STRENGTHS;
  colour: Rgb;
  /** Zero-based. */
  pages: readonly number[];
}

export function watermarkChanges(mark: Watermark): Change[] {
  const text = mark.text.trim();
  if (text === '') return [];
  return mark.pages.map((page) => ({
    kind: 'watermark',
    page,
    text,
    diagonal: mark.diagonal,
    size: SIZES[mark.size],
    opacity: STRENGTHS[mark.strength],
    colour: mark.colour,
  }));
}
