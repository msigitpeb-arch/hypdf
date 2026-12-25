import type { Bounds, Change, Corners, Point } from './engine';

export type Mode =
  | 'text'
  | 'highlight'
  | 'underline'
  | 'strikeOut'
  | 'note'
  | 'rectangle'
  | 'pen';

export const MODES: [Mode, string, string][] = [
  ['text', 'Edit text', 'cursor-text'],
  ['note', 'Add text', 'textbox'],
  ['highlight', 'Highlight', 'highlighter'],
  ['underline', 'Underline', 'text-underline'],
  ['strikeOut', 'Strike out', 'text-strikethrough'],
  ['rectangle', 'Rectangle', 'rectangle'],
  ['pen', 'Pen', 'scribble'],
];

export const HINTS: Record<Mode, string> = {
  text: 'Click a line of text to change it. It keeps its font, size and colour.',
  note: 'Click where the text should start.',
  highlight: 'Drag over text to highlight it.',
  underline: 'Drag over text to underline it.',
  strikeOut: 'Drag over text to strike it out.',
  rectangle: 'Drag to draw a rectangle.',
  pen: 'Drag to draw.',
};

export const COLOURS: [string, string][] = [
  ['Yellow', '#ffd60a'],
  ['Green', '#30b45a'],
  ['Blue', '#1f6feb'],
  ['Red', '#d92d20'],
  ['Black', '#000000'],
];

export type MarkText = 'highlight' | 'underline' | 'strikeOut';
export const marksText = (mode: Mode): mode is MarkText =>
  mode === 'highlight' || mode === 'underline' || mode === 'strikeOut';

/** Red, green and blue from 0 to 1. */
export function toRgb(hex: string): [number, number, number] {
  const channel = (start: number) => parseInt(hex.slice(start, start + 2), 16) / 255;
  return [channel(1), channel(3), channel(5)];
}

export function boundsOf(points: readonly Point[]): Bounds {
  const across = points.map(([x]) => x);
  const down = points.map(([, y]) => y);
  return {
    left: Math.min(...across),
    top: Math.min(...down),
    right: Math.max(...across),
    bottom: Math.max(...down),
  };
}

/** Corners arrive in reading order; a shape needs them in drawing order. */
export const outline = ([a, b, c, d]: Corners) => [a, b, d, c].map((p) => p.join(',')).join(' ');

/** Editing the same line again replaces the earlier edit. */
export function withChange(changes: readonly Change[], next: Change): Change[] {
  if (next.kind !== 'text') return [...changes, next];
  return [...changes.filter((change) => !isEditOf(change, next.page, next.line)), next];
}

export const isEditOf = (change: Change, page: number, line: number) =>
  change.kind === 'text' && change.page === page && change.line === line;

export function describe(change: Change): string {
  switch (change.kind) {
    case 'text':
      return change.text.trim() ? `Text: ${change.text.trim()}` : 'Text removed';
    case 'note':
      return `Added: ${change.text.trim()}`;
    case 'highlight':
      return 'Highlight';
    case 'underline':
      return 'Underline';
    case 'strikeOut':
      return 'Strike out';
    case 'rectangle':
      return 'Rectangle';
    case 'pen':
      return 'Pen';
    case 'picture':
      return 'Signature';
    case 'running':
    case 'watermark':
      return change.text;
  }
}

/** Changes with undo and redo. */
export interface History {
  now: Change[];
  past: Change[][];
  future: Change[][];
}

export const EMPTY: History = { now: [], past: [], future: [] };

export const commit = ({ now, past }: History, next: Change[]): History => ({
  now: next,
  past: [...past, now],
  future: [],
});

export function undo(history: History): History {
  const last = history.past.at(-1);
  if (!last) return history;
  return {
    now: last,
    past: history.past.slice(0, -1),
    future: [history.now, ...history.future],
  };
}

export function redo(history: History): History {
  const [next, ...future] = history.future;
  return next ? { now: next, past: [...history.past, history.now], future } : history;
}
