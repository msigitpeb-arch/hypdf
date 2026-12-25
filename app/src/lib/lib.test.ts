import { describe, expect, it, test } from 'vitest';
import { drag, fits } from './crop';
import type { OpenedFile } from './engine';
import { formatSize, safeName } from './format';
import { byBookmarks, everyN, oddAndEven, pageNames } from './parts';
import { PageList, pageItem } from './pages.svelte';
import { formatRanges, parseRanges } from './ranges';

const file = (pages: number, bookmarks: [string, number][] = []): OpenedFile => ({
  id: 7,
  name: 'Report.pdf',
  size: 1,
  pages: Array.from({ length: pages }, () => [595, 842]),
  bookmarks,
  signed: false,
  problem: null,
});

describe('ranges', () => {
  it('reads pages, ranges and an open end', () => {
    expect(parseRanges(' 1-3, 5 ,7- ', 8).groups).toEqual([[0, 1, 2], [4], [6, 7]]);
    expect(parseRanges('', 8).groups).toEqual([]);
  });

  it.each(['0', '9', '3-9', '4-2', 'a', '1--2', '-3', '1.5'])('refuses %s', (text) => {
    expect(parseRanges(text, 8).error).toBeTruthy();
  });

  it('writes pages back as ranges', () => {
    expect(formatRanges([0, 1, 2, 4, 6, 7])).toBe('1-3, 5, 7-8');
    expect(formatRanges([])).toBe('');
  });
});

test('image names sort in page order', () => {
  expect(pageNames(file(12), [1, 11]).map((name) => name.slice(-7))).toEqual(['page 02', 'page 12']);
});

describe('split parts', () => {
  const summary = (parts: ReturnType<typeof everyN>) =>
    parts.map((part) => [part.name, part.picks.map((pick) => pick.page)]);

  it('cuts every N pages with a shorter last part', () => {
    expect(summary(everyN(file(5), 2))).toEqual([
      ['Report pages 1-2', [0, 1]],
      ['Report pages 3-4', [2, 3]],
      ['Report page 5', [4]],
    ]);
  });

  it('leaves out the even half of a single page', () => {
    expect(summary(oddAndEven(file(1)))).toEqual([['Report odd pages', [0]]]);
  });

  it('cuts at bookmarks and keeps the pages before the first', () => {
    const marks: [string, number][] = [['B: two', 3], ['A/one', 1], ['Same page', 3]];
    expect(summary(byBookmarks(file(5, marks)))).toEqual([
      ['Report 1 start', [0]],
      ['Report 2 A one', [1, 2]],
      ['Report 3 B two', [3, 4]],
    ]);
  });
});

describe('page list', () => {
  const list = () => {
    const pages = new PageList();
    pages.reset([0, 1, 2, 3].map((page) => pageItem(0, page)));
    return pages;
  };
  const order = (pages: PageList) => pages.items.map((item) => item.page);
  const keys = (pages: PageList, ...places: number[]) =>
    new Set(places.map((place) => pages.items[place]!.key));

  it('moves several pages together and undoes it', () => {
    const pages = list();
    pages.move(keys(pages, 0, 2), 4);
    expect(order(pages)).toEqual([1, 3, 0, 2]);
    pages.undo();
    expect(order(pages)).toEqual([0, 1, 2, 3]);
    expect(pages.canUndo).toBe(false);
  });

  it('stops at both ends when shifting', () => {
    const pages = list();
    pages.shift(keys(pages, 0), -1);
    pages.shift(keys(pages, 3), 1);
    expect(pages.canUndo).toBe(false);
    pages.shift(keys(pages, 1), 1);
    expect(order(pages)).toEqual([0, 2, 1, 3]);
  });

  it('selects a range with shift and drops removed pages from it', () => {
    const pages = list();
    pages.toggle(pages.items[1]!.key, false);
    pages.toggle(pages.items[3]!.key, true);
    expect(pages.selected.size).toBe(3);
    pages.remove(keys(pages, 2));
    expect(pages.selected.size).toBe(2);
  });

  it('gives copies their own place and rotation', () => {
    const pages = list();
    pages.duplicate(keys(pages, 1));
    pages.rotate(keys(pages, 2));
    expect(pages.items.map((item) => [item.page, item.rotate])).toEqual([
      [0, 0], [1, 0], [1, 90], [2, 0], [3, 0],
    ]);
  });
});

describe('format', () => {
  it('rounds sizes down', () => {
    expect(formatSize(10 * 1024 * 1024 - 1)).toBe('9.99 MB');
    expect(formatSize(2048)).toBe('2 KB');
  });

  it('removes characters Windows refuses', () => {
    expect(safeName('a/b: c?. ')).toBe('a b c');
  });
});

describe('crop frame', () => {
  const page: [number, number] = [72 * 4, 72 * 8];
  const start = { top: 10, right: 5, bottom: 0, left: 5 };

  it('moves one corner and stops at the page edge', () => {
    expect(drag(start, ['left', 'top'], { x: 3, y: -50 }, page)).toEqual({ ...start, left: 8, top: 0 });
  });

  it('moves the whole frame without resizing it', () => {
    const moved = drag(start, ['top', 'right', 'bottom', 'left'], { x: 100, y: -4 }, page);
    expect(moved).toEqual({ top: 6, right: 0, bottom: 4, left: 10 });
  });

  it('keeps a minimum size', () => {
    const moved = drag(start, ['right'], { x: -1000, y: 0 }, page);
    expect(fits(moved, page)).toBe(true);
    expect(fits({ ...start, left: 100 }, page)).toBe(false);
  });
});
