import type { Report } from './engine';
import { plural } from './format';

type Wording = [one: string, several: string];

const TAGS = 'had accessibility tags for screen readers. They are not in the result.';
const SCRIPTS = 'had scripts, such as calculated form fields. They are not in the result.';
const WORDINGS: Record<string, Wording> = {
  signature: [
    'was signed. The copy is no longer signed.',
    'were signed. The result is no longer signed.',
  ],
  tags: [TAGS, TAGS],
  scripts: [SCRIPTS, SCRIPTS],
  xfa: [
    'had an XFA form. Only its standard fields are in the result.',
    'had XFA forms. Only their standard fields are in the result.',
  ],
  labels: [
    'had its own page labels, such as i, ii, iii. The result counts from 1.',
    'had their own page labels, such as i, ii, iii. The result counts from 1.',
  ],
};

export interface LossGroup {
  kind: string;
  text: string;
  files: string[];
}

/** One line for each kind of loss, naming the file if there is only one. */
export function groupLosses(losses: Report['losses']): LossGroup[] {
  const byKind = new Map<string, string[]>();
  for (const { kind, file } of losses) byKind.set(kind, [...(byKind.get(kind) ?? []), file]);
  return [...byKind].map(([kind, files]) => {
    const [one, several] = WORDINGS[kind] ?? ['', ''];
    const text =
      files.length === 1 ? `${files[0]} ${one}` : `${plural(files.length, 'file')} ${several}`;
    return { kind, text, files };
  });
}
