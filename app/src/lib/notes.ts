export interface Notes {
  title: string;
  points: { lead: string; text: string }[];
}

const TITLE = /^\*\*[^*]+\*\*\s*·\s*(.+)$/m;
const POINT = /^- (?:\*\*(.+?)\*\*\s*)?(.*)$/gm;

/** Reads the release notes in docs/releases, which all have the same simple form. */
export function readNotes(markdown: string): Notes {
  return {
    title: TITLE.exec(markdown)?.[1]?.trim() ?? '',
    points: [...markdown.matchAll(POINT)].map(([, lead = '', text = '']) => ({ lead, text })),
  };
}
