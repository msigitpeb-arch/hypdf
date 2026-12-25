import { POINTS_PER_MM } from './crop';
import type { Anchor, Change } from './engine';

export type Edge = 'top' | 'bottom';

export interface Slot {
  edge: Edge;
  anchor: Anchor;
  /** May hold {page}, {total} and {file}. */
  text: string;
}

export interface Running {
  slots: readonly Slot[];
  /** Zero-based pages in order. */
  pages: readonly number[];
  /** The number on the first of these pages. */
  first: number;
  /** Of the letters, in points. */
  size: number;
  /** From the edges of the page, in millimetres. */
  distance: number;
  /** Name of the PDF without its ending. */
  file: string;
}

export const FORMATS = [
  ['{page}', '1'],
  ['Page {page}', 'Page 1'],
  ['{page} / {total}', '1 / 10'],
  ['Page {page} of {total}', 'Page 1 of 10'],
  ['custom', 'Custom'],
] as const;

export const isValid = ({ first, size, distance }: Pick<Running, 'first' | 'size' | 'distance'>) =>
  Number.isInteger(first) && first >= 0 && size >= 4 && size <= 72 && distance >= 0 && distance <= 100;

/** One line of text for each page and filled slot. */
export function runningChanges({ slots, pages, first, size, distance, file }: Running): Change[] {
  const filled = slots.filter(({ text }) => text.trim() !== '');
  const values = (index: number): Record<string, string> => ({
    page: String(first + index),
    total: String(first + pages.length - 1),
    file,
  });
  return pages.flatMap((page, index) => {
    const known = values(index);
    return filled.map(({ edge, anchor, text }) => ({
      kind: 'running' as const,
      page,
      edge,
      anchor,
      text: text.trim().replace(/\{(page|total|file)\}/g, (_, name: string) => known[name] ?? ''),
      size,
      distance: distance * POINTS_PER_MM,
    }));
  });
}
