import { expect, test } from 'vitest';
import { isValid, runningChanges, type Running } from './running';

const base: Running = {
  slots: [{ edge: 'bottom', anchor: 'centre', text: 'Page {page} of {total}' }],
  pages: [1, 2, 4],
  first: 1,
  size: 10,
  distance: 25.4,
  file: 'report',
};
const texts = (running: Running) =>
  runningChanges(running).map((change) => ('text' in change ? [change.page, change.text] : []));

test('numbers count the chosen pages, not the pages of the file', () => {
  expect(texts(base)).toEqual([[1, 'Page 1 of 3'], [2, 'Page 2 of 3'], [4, 'Page 3 of 3']]);
  expect(texts({ ...base, first: 5 })[2]).toEqual([4, 'Page 7 of 7']);
  expect(runningChanges(base)[0]).toMatchObject({ distance: 72, size: 10, edge: 'bottom' });
});

test('empty fields are left out and a file name is not read as a placeholder', () => {
  const slots = [
    { edge: 'top', anchor: 'left', text: '  ' },
    { edge: 'top', anchor: 'right', text: ' {file} {date} ' },
  ] as const;
  expect(texts({ ...base, slots, pages: [0], file: 'a{page}$&' })).toEqual([[0, 'a{page}$& {date}']]);
});

test('impossible settings are found', () => {
  expect(isValid(base)).toBe(true);
  for (const wrong of [{ first: 1.5 }, { first: -1 }, { size: 0 }, { distance: -1 }, { size: NaN }]) {
    expect(isValid({ ...base, ...wrong })).toBe(false);
  }
});
