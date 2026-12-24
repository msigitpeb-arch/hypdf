export type Parsed = { groups: number[][]; error: null } | { groups: null; error: string };

const RANGE = /^(\d+)(?:\s*-\s*(\d*))?$/;

/** Reads "1-5, 8, 12-" as groups of zero-based pages. An open end runs to the last page. */
export function parseRanges(text: string, pageCount: number): Parsed {
  const fail = (error: string): Parsed => ({ groups: null, error });
  const groups: number[][] = [];
  for (const part of text.split(',').map((p) => p.trim())) {
    if (part === '') continue;
    const match = RANGE.exec(part);
    if (!match) return fail(`"${part}" is not a page or range. Try 1-5, 8.`);
    const first = Number(match[1]);
    const last = match[2] === undefined ? first : match[2] === '' ? pageCount : Number(match[2]);
    if (first < 1 || first > pageCount || last > pageCount) {
      return fail(`This file has pages 1 to ${pageCount}.`);
    }
    if (last < first) return fail(`Write ${part} from low to high.`);
    groups.push(Array.from({ length: last - first + 1 }, (_, i) => first - 1 + i));
  }
  return { groups, error: null };
}

/** The opposite of `parseRanges` for sorted pages: [0, 1, 2, 7] becomes "1-3, 8". */
export function formatRanges(pages: number[]): string {
  const parts: string[] = [];
  let start = 0;
  for (let i = 1; i <= pages.length; i++) {
    const previous = pages[i - 1] ?? 0;
    if (pages[i] === previous + 1) continue;
    const first = pages[start] ?? 0;
    parts.push(first === previous ? `${first + 1}` : `${first + 1}-${previous + 1}`);
    start = i;
  }
  return parts.join(', ');
}
