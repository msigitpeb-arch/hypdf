import { describe as group, expect, test } from 'vitest';
import { commit, describe, EMPTY, outline, redo, toRgb, undo, withChange } from './edits';
import type { Change } from './engine';
import { noteArea } from './note';

const text = (line: number, value: string): Change => ({
  kind: 'text',
  page: 0,
  line,
  text: value,
  anchor: 'left',
});

group('changes', () => {
  test('a second edit of a line replaces the first', () => {
    const changes = withChange(withChange([text(1, 'a')], text(2, 'b')), text(1, 'c'));
    expect(changes).toEqual([text(2, 'b'), text(1, 'c')]);
  });

  test('the same line number on another page is another line', () => {
    const other = { ...text(1, 'b'), page: 3 };
    expect(withChange([text(1, 'a')], other)).toEqual([text(1, 'a'), other]);
  });

  test('undo and redo walk through the steps', () => {
    const first = commit(EMPTY, [text(1, 'a')]);
    const second = commit(first, [text(1, 'b')]);
    expect(undo(second).now).toEqual(first.now);
    expect(undo(undo(undo(second))).now).toEqual([]);
    expect(redo(undo(second)).now).toEqual(second.now);
    expect(redo(commit(undo(second), [])).now).toEqual([]);
  });

  test('removed text is named as such', () => {
    expect(describe(text(1, ' '))).toBe('Text removed');
  });
});

test('colours become shares of full brightness', () => {
  expect(toRgb('#ff0033')).toEqual([1, 0, 0.2]);
});

test('an outline goes around the corners', () => {
  expect(outline([[0, 0], [9, 0], [0, 5], [9, 5]])).toBe('0,0 9,0 9,5 0,5');
});

group('added text', () => {
  const measure = (line: string, size: number) => line.length * size * 0.5;
  const area = (x: number, y: number, value: string) =>
    noteArea([x, y], value, 10, [200, 300], measure);

  test('grows with its longest line and number of lines', () => {
    const one = area(20, 20, 'abcd');
    const two = area(20, 20, 'abcd\nabcdefgh');
    expect(two.right - two.left).toBeGreaterThan(one.right - one.left);
    expect(two.bottom - two.top).toBeGreaterThan(one.bottom - one.top);
  });

  test('stays on the page', () => {
    const { left, top, right, bottom } = area(195, 299, 'abcdefgh');
    expect(right).toBeLessThanOrEqual(200);
    expect(bottom).toBeLessThanOrEqual(300);
    expect(Math.min(left, top)).toBeGreaterThanOrEqual(0);
  });

  test('makes room for lines that wrap', () => {
    const long = area(0, 0, 'a'.repeat(100));
    expect(long.right).toBe(200);
    expect(long.bottom - long.top).toBeGreaterThan(36);
  });
});
