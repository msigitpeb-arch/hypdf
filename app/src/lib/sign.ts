import type { Bounds, Change } from './engine';

export type Placed = Extract<Change, { kind: 'picture' }>;

/** A picture the engine knows by number. */
export interface Signature {
  picture: number;
  url: string;
  /** Width divided by height. */
  ratio: number;
}

type Size = readonly [number, number];

/** In points. */
const FIRST_WIDTH = 160;
const SMALLEST = 12;

const clamp = (value: number, most: number) => Math.max(0, Math.min(value, most));

const boxAt = (left: number, top: number, width: number, height: number): Bounds => ({
  left,
  top,
  right: left + width,
  bottom: top + height,
});

/** Lower right, where most documents are signed. */
export function firstArea(ratio: number, [width, height]: Size): Bounds {
  const wide = Math.min(FIRST_WIDTH, width * 0.4, height * 0.2 * ratio);
  const tall = wide / ratio;
  return boxAt(width * 0.9 - wide, height * 0.85 - tall, wide, tall);
}

export function moveArea(area: Bounds, across: number, down: number, [width, height]: Size): Bounds {
  const wide = area.right - area.left;
  const tall = area.bottom - area.top;
  const left = clamp(area.left + across, width - wide);
  return boxAt(left, clamp(area.top + down, height - tall), wide, tall);
}

/** Changes the size from the lower right corner and keeps the proportions. */
export function resizeArea(area: Bounds, by: number, [width, height]: Size): Bounds {
  const wide = area.right - area.left;
  const ratio = wide / (area.bottom - area.top);
  const most = Math.min(width - area.left, (height - area.top) * ratio);
  const next = Math.min(Math.max(wide + by, SMALLEST), most);
  return boxAt(area.left, area.top, next, next / ratio);
}

/** The same signature in the same place on every page that does not have it there yet. */
export function onEveryPage(placed: Placed, all: readonly Change[], pages: readonly Size[]): Placed[] {
  const [width, height] = pages[placed.page]!;
  const { left, top, right, bottom } = placed.area;
  const has = new Set(
    all.flatMap((c) => (c.kind === 'picture' && c.picture === placed.picture ? [c.page] : [])),
  );
  return pages.flatMap((size, page) => {
    if (has.has(page)) return [];
    const scale = Math.min(size[0] / width, size[1] / height);
    const [wide, tall] = [(right - left) * scale, (bottom - top) * scale];
    const x = (left / width) * size[0];
    const y = (top / height) * size[1];
    const area = moveArea(boxAt(x, y, wide, tall), 0, 0, size);
    return [{ ...placed, page, area }];
  });
}
