import { expect, it } from 'vitest';
import type { OpenedFile } from './engine';
import { PageList, blankItem, pageItem } from './pages.svelte';
import { readSaved } from './saved.svelte';
import { inOrder, newStep, plan, type Settings } from './workflow';

const file = (id: number, name: string, pages: number): OpenedFile => ({
  id,
  name,
  size: 1,
  pages: Array.from({ length: pages }, () => [600, 800]),
  bookmarks: [],
  signed: false,
  problem: null,
});
const input = (id: number, name: string, pages: number) => ({
  file: file(id, name, pages),
  pages: Array.from({ length: pages }, (_, page) => page),
});
const run = (inputs: ReturnType<typeof input>[], ...steps: Settings[]) =>
  plan(inputs, steps.map(newStep));
const A = input(1, 'A.pdf', 3);
const B = input(2, 'B.pdf', 2);
const crop = { top: 25.4, right: 0, bottom: 0, left: 0 };

it('merges, splits and zips in the order of the steps', () => {
  const { order, problem } = run([A, B], { kind: 'merge' }, { kind: 'split', size: 2 }, { kind: 'zip' });
  expect(problem).toBeNull();
  expect(order.target).toBe('zip');
  expect(order.parts.map(({ name }) => name)).toEqual([
    'A merged pages 1-2',
    'A merged pages 3-4',
    'A merged page 5',
  ]);
  expect(order.parts[1]!.picks).toMatchObject([{ file: 1, page: 2 }, { file: 2, page: 0 }]);
});

it('works on every file on its own without a merge', () => {
  const { order } = run([A, B], { kind: 'remove', pages: '1' });
  expect(order.target).toBe('folder');
  expect(order.parts.map(({ picks }) => picks.length)).toEqual([2, 1]);
  expect(run([A], { kind: 'keep', pages: '3, 1' }).order).toMatchObject({
    target: 'file',
    parts: [{ picks: [{ page: 2 }, { page: 0 }] }],
  });
});

it('turns an earlier crop along with the page and adds crops up', () => {
  const quarter: Settings = { kind: 'rotate', pages: '1', turn: '90' };
  const { order } = run([A], { kind: 'crop', margins: crop }, quarter, { kind: 'crop', margins: crop });
  const [first, second] = order.parts[0]!.picks;
  expect(first).toMatchObject({ rotate: 90, crop: { top: 72, right: 72, bottom: 0, left: 0 } });
  expect(second).toMatchObject({ rotate: 0, crop: { top: 144, right: 0, bottom: 0, left: 0 } });
});

it.each<[string, Settings]>([
  ['pages 1 to 2', { kind: 'keep', pages: '3' }],
  ['Type the pages', { kind: 'keep', pages: '' }],
  ['every page', { kind: 'remove', pages: '1-' }],
  ['too little', { kind: 'crop', margins: { ...crop, left: 210 } }],
  ['1 or more', { kind: 'split', size: 0 }],
  ['above zero', { kind: 'compress', mode: 'target', amount: 0, unit: 'MB' }],
])('says what is wrong: %s', (text, step) => {
  expect(run([B], step).problem?.text).toContain(text);
});

it('keeps compress and zip at the end', () => {
  const steps = (['zip', 'compress', 'merge'] as const).map((kind) => newStep({ kind } as Settings));
  expect(inOrder(steps).map(({ kind }) => kind)).toEqual(['merge', 'compress', 'zip']);
});

it('reads saved workflows and drops what it does not know', () => {
  const text = JSON.stringify([{ name: 'x', steps: [{ kind: 'split' }, { kind: 'gone' }, null] }, 7, {}]);
  expect(readSaved(text)).toEqual([{ name: 'x', steps: [{ kind: 'split', size: 1 }] }]);
  expect(readSaved('{')).toEqual([]);
});

it('cuts pages into files, adds empty pages and redoes', () => {
  const list = new PageList();
  list.reset([0, 1, 2].map((page) => pageItem(1, page)));
  list.toggle(list.items[1]!.key, false);
  list.toggleCut(list.selected);
  list.insert([blankItem([100, 200])]);
  list.rotate(new Set([list.items[2]!.key]), 270);
  expect(list.parts.map((part) => part.length)).toEqual([1, 3]);
  expect(list.picks[2]).toEqual({ blank: [200, 100] });
  list.undo();
  list.undo();
  list.redo();
  expect(list.picks[2]).toEqual({ blank: [100, 200] });
  expect(list.canRedo).toBe(true);
  list.reverse();
  expect(list.canRedo).toBe(false);
});
