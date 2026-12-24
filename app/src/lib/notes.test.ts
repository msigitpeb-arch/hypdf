import { expect, test } from 'vitest';
import { readNotes } from './notes';

test('reads the title and the points of release notes', () => {
  const notes = readNotes(
    '**Hyper PDF 0.3.0** · Two fixes\n\n- **Edits stay.** They were lost.\n- Smaller files\n',
  );
  expect(notes).toEqual({
    title: 'Two fixes',
    points: [
      { lead: 'Edits stay.', text: 'They were lost.' },
      { lead: '', text: 'Smaller files' },
    ],
  });
});

test('accepts an update without notes', () => {
  expect(readNotes('')).toEqual({ title: '', points: [] });
});
