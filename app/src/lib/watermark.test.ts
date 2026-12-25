import { expect, test } from 'vitest';
import type { OpenedFile } from './engine';
import { chosenPages } from './parts';
import { watermarkChanges, type Watermark } from './watermark';

const mark: Watermark = {
  text: ' DRAFT ',
  diagonal: true,
  size: 'large',
  strength: 'light',
  colour: [1, 0, 0],
  pages: [0, 2],
};

test('each chosen page gets the same watermark', () => {
  const changes = watermarkChanges(mark);
  expect(changes.map(({ page }) => page)).toEqual([0, 2]);
  expect(changes[1]).toMatchObject({ text: 'DRAFT', size: 0.95, opacity: 0.12 });
  expect(watermarkChanges({ ...mark, text: '  ' })).toEqual([]);
});

test('chosen pages are in order, once each, and all without a choice', () => {
  const file = { pages: Array(5).fill([595, 842]) } as unknown as OpenedFile;
  expect(chosenPages(file, '4, 1-2, 2')).toEqual([0, 1, 3]);
  expect(chosenPages(file, ' ')).toEqual([0, 1, 2, 3, 4]);
  expect(chosenPages(file, '9')).toEqual([]);
});
