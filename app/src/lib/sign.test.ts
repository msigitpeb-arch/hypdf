import { expect, test } from 'vitest';
import { removePaper, strokePath, visibleArea } from './ink';
import { firstArea, moveArea, onEveryPage, resizeArea, type Placed } from './sign';

const A4 = [595, 842] as const;
const area = { left: 100, top: 100, right: 200, bottom: 150 };

test('a new signature keeps its proportions and fits any page', () => {
  for (const [ratio, size] of [[3, A4], [0.2, A4], [20, [60, 40] as const]] as const) {
    const box = firstArea(ratio, size);
    expect((box.right - box.left) / (box.bottom - box.top)).toBeCloseTo(ratio);
    expect(box.left >= 0 && box.top >= 0 && box.right <= size[0] && box.bottom <= size[1]).toBe(true);
  }
});

test('moving stops at the edge of the page', () => {
  expect(moveArea(area, -500, 2000, A4)).toEqual({ left: 0, top: 792, right: 100, bottom: 842 });
});

test('resizing keeps the proportions, a smallest size and the page', () => {
  expect(resizeArea(area, 50, A4)).toEqual({ left: 100, top: 100, right: 250, bottom: 175 });
  expect(resizeArea(area, -500, A4).right).toBe(112);
  expect(resizeArea(area, 5000, A4).right).toBe(595);
});

test('copies skip pages that have the signature and stay on smaller pages', () => {
  const placed: Placed = { kind: 'picture', page: 0, picture: 4, area };
  const pages = [A4, A4, [297.5, 421] as const];
  const copies = onEveryPage(placed, [placed, { ...placed, page: 1 }], pages);
  expect(copies.map(({ page }) => page)).toEqual([2]);
  expect(Object.values(copies[0]!.area).map(Math.round)).toEqual([50, 50, 100, 75]);
});

test('a dot is a stroke too', () => {
  expect(strokePath([[1, 2]])).toBe('M1,2 L1,2');
  expect(strokePath([[0, 0], [2, 2], [4, 0]])).toBe('M0,0 Q2,2 3,1 L4,0');
});

test('light paper disappears and ink stays', () => {
  const data = new Uint8ClampedArray([240, 235, 225, 255, 20, 30, 90, 255]);
  removePaper(data);
  expect([data[3], data[7]]).toEqual([0, 255]);
  expect(visibleArea(data, 2)).toEqual({ left: 1, top: 0, width: 1, height: 1 });
  expect(visibleArea(new Uint8ClampedArray(8), 2)).toBeNull();
});
