import { describe, expect, it } from 'vitest';
import { groupLosses } from './losses';

describe('groupLosses', () => {
  it('has nothing to say without losses', () => {
    expect(groupLosses([])).toEqual([]);
  });

  it('names the file when only one lost something', () => {
    const [group] = groupLosses([{ kind: 'labels', file: 'a.pdf' }]);
    expect(group?.text).toBe(
      'a.pdf had its own page labels, such as i, ii, iii. The result counts from 1.',
    );
  });

  it('puts files with the same loss on one line and keeps every name', () => {
    const groups = groupLosses([
      { kind: 'tags', file: 'a.pdf' },
      { kind: 'signature', file: 'a.pdf' },
      { kind: 'tags', file: 'b.pdf' },
    ]);
    expect(groups.map(({ kind, files }) => [kind, files])).toEqual([
      ['tags', ['a.pdf', 'b.pdf']],
      ['signature', ['a.pdf']],
    ]);
    expect(groups[0]?.text).toBe(
      '2 files had accessibility tags for screen readers. They are not in the result.',
    );
  });
});
