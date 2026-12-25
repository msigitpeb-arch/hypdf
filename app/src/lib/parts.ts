import type { OpenedFile, PagePick } from './engine';
import { baseName, safeName } from './format';
import { formatRanges, parseRanges } from './ranges';

/** A part made of file pages only. */
export interface PagePart {
  name: string;
  picks: PagePick[];
}

export const plainPick = (file: number, page: number): PagePick => ({
  file,
  page,
  rotate: 0,
  crop: null,
});

export const allPages = (file: OpenedFile) => file.pages.map((_, page) => page);

/** The pages of a range in order, or all pages if it is empty. */
export function chosenPages(file: OpenedFile, range: string): number[] {
  if (range.trim() === '') return allPages(file);
  const chosen = new Set(parseRanges(range, file.pages.length).groups?.flat());
  return [...chosen].sort((a, b) => a - b);
}

const part = (file: OpenedFile, label: string, pages: number[]): PagePart => ({
  name: `${baseName(file.name)} ${label}`,
  picks: pages.map((page) => plainPick(file.id, page)),
});

const pagesLabel = (pages: number[]) =>
  `${pages.length === 1 ? 'page' : 'pages'} ${formatRanges(pages)}`;

export const byGroups = (file: OpenedFile, groups: number[][]) =>
  groups.map((pages) => part(file, pagesLabel(pages), pages));

export function everyN(file: OpenedFile, size: number): PagePart[] {
  const pages = allPages(file);
  const groups: number[][] = [];
  for (let i = 0; i < pages.length; i += size) groups.push(pages.slice(i, i + size));
  return byGroups(file, groups);
}

export function oddAndEven(file: OpenedFile): PagePart[] {
  const pages = allPages(file);
  const halves: [string, number[]][] = [
    ['odd pages', pages.filter((page) => page % 2 === 0)],
    ['even pages', pages.filter((page) => page % 2 === 1)],
  ];
  return halves.filter(([, half]) => half.length > 0).map(([label, half]) => part(file, label, half));
}

/** One name for each page, with zeros in front so that files sort in page order. */
export function pageNames(file: OpenedFile, pages: number[]): string[] {
  const digits = String(file.pages.length).length;
  return pages.map((page) => `${baseName(file.name)} page ${String(page + 1).padStart(digits, '0')}`);
}

/** One file per top-level bookmark; pages before the first one form a file of their own. */
export function byBookmarks(file: OpenedFile): PagePart[] {
  const pages = allPages(file);
  const starts = new Map<number, string>();
  for (const [title, page] of file.bookmarks) if (!starts.has(page)) starts.set(page, title);
  if (!starts.has(0)) starts.set(0, 'start');
  const sorted = [...starts].sort(([a], [b]) => a - b);
  return sorted.map(([start, title], i) => {
    const label = `${i + 1} ${safeName(title)}`.trim();
    return part(file, label, pages.slice(start, sorted[i + 1]?.[0]));
  });
}
