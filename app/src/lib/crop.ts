import type { Margins } from './engine';

export const SIDES = ['top', 'right', 'bottom', 'left'] as const;
export type Side = (typeof SIDES)[number];

export const POINTS_PER_MM = 72 / 25.4;
/** Smallest page side a crop may leave, in millimetres. */
const MIN_SIDE = 5;

export const toMm = (points: number) => points / POINTS_PER_MM;
export const toPoints = (margins: Margins): Margins => ({
  top: margins.top * POINTS_PER_MM,
  right: margins.right * POINTS_PER_MM,
  bottom: margins.bottom * POINTS_PER_MM,
  left: margins.left * POINTS_PER_MM,
});

export const isCropped = (margins: Margins) => SIDES.some((side) => margins[side] > 0);

export const isValid = (margins: Margins) =>
  SIDES.every((side) => Number.isFinite(margins[side]) && margins[side] >= 0);

/** Whether the margins leave something of a page given in points. */
export const fits = (margins: Margins, [width, height]: [number, number]) =>
  toMm(width) - margins.left - margins.right >= MIN_SIDE &&
  toMm(height) - margins.top - margins.bottom >= MIN_SIDE;

/** Moves the dragged sides by a distance in millimetres; opposite sides together move the frame. */
export function drag(
  start: Margins,
  sides: readonly Side[],
  by: { x: number; y: number },
  size: [number, number],
): Margins {
  const next = { ...start };
  const axis = (low: Side, high: Side, distance: number, length: number) => {
    const total = toMm(length);
    const both = sides.includes(low) && sides.includes(high);
    const most = (other: Side) => total - MIN_SIDE - start[other];
    if (both) {
      const moved = Math.min(Math.max(distance, -start[low]), start[high]);
      next[low] = start[low] + moved;
      next[high] = start[high] - moved;
    } else if (sides.includes(low)) {
      next[low] = Math.min(Math.max(start[low] + distance, 0), most(high));
    } else if (sides.includes(high)) {
      next[high] = Math.min(Math.max(start[high] - distance, 0), most(low));
    }
  };
  axis('left', 'right', by.x, size[0]);
  axis('top', 'bottom', by.y, size[1]);
  for (const side of SIDES) next[side] = Math.round(next[side] * 10) / 10;
  return next;
}
