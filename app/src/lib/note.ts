import type { Bounds, Point } from './engine';

/** How the engine spaces the lines of added text. */
export const LINE_HEIGHT = 1.2;
/** Room after the last letter, relative to the font size, so that a line never wraps early. */
const SLACK = 0.6;

let canvas: CanvasRenderingContext2D | null = null;

function widthOf(line: string, size: number): number {
  canvas ??= document.createElement('canvas').getContext('2d');
  if (!canvas) return line.length * size;
  canvas.font = '100px Arial, Helvetica, sans-serif';
  return (canvas.measureText(line).width * size) / 100;
}

/** The area for added text, kept on the page. Lines too long for the page wrap. */
export function noteArea(
  [x, y]: Point,
  text: string,
  size: number,
  [width, height]: [number, number],
  measure = widthOf,
): Bounds {
  const widths = text.split('\n').map((line) => measure(line, size) + size * SLACK);
  const wide = Math.min(Math.max(...widths, size), width);
  const lines = widths.reduce((sum, line) => sum + (line > wide ? Math.ceil(line / wide) + 1 : 1), 0);
  const tall = Math.min((lines * LINE_HEIGHT + 0.2) * size, height);
  const left = Math.max(0, Math.min(x, width - wide));
  const top = Math.max(0, Math.min(y, height - tall));
  return { left, top, right: left + wide, bottom: top + tall };
}
