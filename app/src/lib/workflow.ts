import { fits, isCropped, isValid, toPoints } from './crop';
import type { Margins, OpenedFile, Order, PagePick } from './engine';
import { baseName, UNITS, type Unit } from './format';
import type { PagePart } from './parts';
import { formatRanges, parseRanges } from './ranges';

export type Turn = '90' | '180' | '270';

export type Settings =
  | { kind: 'merge' }
  | { kind: 'keep'; pages: string }
  | { kind: 'remove'; pages: string }
  /** All pages when `pages` is empty. */
  | { kind: 'rotate'; pages: string; turn: Turn }
  /** Margins in millimetres. */
  | { kind: 'crop'; margins: Margins }
  | { kind: 'split'; size: number | null }
  | { kind: 'compress'; mode: 'lossless' | 'target'; amount: number | null; unit: Unit }
  | { kind: 'zip' };

export type Step = Settings & { key: number };
export type Kind = Settings['kind'];

export const KINDS: Record<Kind, { name: string; icon: string; start: Settings }> = {
  merge: { name: 'Merge', icon: 'browsers', start: { kind: 'merge' } },
  keep: { name: 'Keep pages', icon: 'squares-four', start: { kind: 'keep', pages: '' } },
  remove: { name: 'Delete pages', icon: 'trash', start: { kind: 'remove', pages: '' } },
  rotate: { name: 'Rotate', icon: 'arrow-clockwise', start: { kind: 'rotate', pages: '', turn: '90' } },
  crop: {
    name: 'Crop',
    icon: 'crop',
    start: { kind: 'crop', margins: { top: 10, right: 10, bottom: 10, left: 10 } },
  },
  split: { name: 'Split', icon: 'scissors', start: { kind: 'split', size: 1 } },
  compress: {
    name: 'Compress',
    icon: 'lightning',
    start: { kind: 'compress', mode: 'lossless', amount: 10, unit: 'MB' },
  },
  zip: { name: 'Zip', icon: 'file-zip', start: { kind: 'zip' } },
};

let nextKey = 0;
export const newStep = (settings: Settings): Step => ({ ...structuredClone(settings), key: nextKey++ });

/** Compressing and zipping work on finished files, so they come last and only once. */
const LAST: Kind[] = ['compress', 'zip'];
export const isLast = ({ kind }: Settings) => LAST.includes(kind);
export const inOrder = (steps: Step[]) =>
  steps.toSorted((a, b) => LAST.indexOf(a.kind) - LAST.indexOf(b.kind));

type Doc = PagePart;

export interface Input {
  file: OpenedFile;
  /** Zero-based. */
  pages: number[];
}

export interface Plan {
  order: Order;
  /** What each step leaves, by its key. */
  after: Map<number, { files: number; pages: number }>;
  /** The first step that cannot work, and why. */
  problem: { key: number; text: string } | null;
}

/** Works out the pages of every result without touching a file. */
export function plan(inputs: Input[], steps: Step[]): Plan {
  const sizes = new Map(inputs.map(({ file }) => [file.id, file.pages]));
  let docs: Doc[] = inputs.map(({ file, pages }) => ({
    name: baseName(file.name),
    picks: pages.map((page) => ({ file: file.id, page, rotate: 0, crop: null })),
  }));
  const order: Order = { parts: [], target: 'file' };
  const after: Plan['after'] = new Map();
  for (const step of steps) {
    try {
      if (step.kind === 'compress') order.compression = { limit: limitOf(step) };
      else if (step.kind === 'zip') order.target = 'zip';
      else docs = apply(docs, step, sizes);
    } catch (error) {
      const text = error instanceof Error ? error.message : String(error);
      return { order, after, problem: { key: step.key, text } };
    }
    const pages = docs.reduce((sum, { picks }) => sum + picks.length, 0);
    after.set(step.key, { files: docs.length, pages });
  }
  if (order.target !== 'zip' && docs.length > 1) order.target = 'folder';
  return { order: { ...order, parts: docs }, after, problem: null };
}

type PageStep = Exclude<Settings, { kind: 'compress' | 'zip' }>;
type Sizes = Map<number, [number, number][]>;

function apply(docs: Doc[], step: PageStep, sizes: Sizes): Doc[] {
  switch (step.kind) {
    case 'merge':
      return merge(docs);
    case 'keep':
    case 'remove':
      return docs.map((doc) => choose(doc, step));
    case 'rotate':
      return docs.map((doc) => rotate(doc, step.pages, Number(step.turn)));
    case 'crop':
      return docs.map((doc) => crop(doc, step.margins, sizes));
    case 'split':
      return docs.flatMap((doc) => split(doc, step.size));
  }
}

function merge(docs: Doc[]): Doc[] {
  const [first, ...rest] = docs;
  if (!first || rest.length === 0) return docs;
  return [{ name: `${first.name} merged`, picks: docs.flatMap(({ picks }) => picks) }];
}

/** Zero-based places from "1-5, 8". */
function placesIn(doc: Doc, text: string): number[] {
  const { groups, error } = parseRanges(text, doc.picks.length);
  if (error !== null) throw new Error(`${doc.name}: ${error}`);
  return groups.flat();
}

function choose(doc: Doc, { kind, pages }: { kind: 'keep' | 'remove'; pages: string }): Doc {
  const places = placesIn(doc, pages);
  if (places.length === 0) throw new Error('Type the pages, for example 1-5, 8.');
  const chosen = new Set(places);
  const picks =
    kind === 'keep'
      ? places.flatMap((place) => doc.picks[place] ?? [])
      : doc.picks.filter((_, place) => !chosen.has(place));
  if (picks.length === 0) throw new Error(`This would delete every page of ${doc.name}.`);
  return { ...doc, picks };
}

function rotate(doc: Doc, pages: string, by: number): Doc {
  const places = new Set(placesIn(doc, pages));
  const turns = (place: number) => places.size === 0 || places.has(place);
  return { ...doc, picks: doc.picks.map((pick, place) => (turns(place) ? turned(pick, by) : pick)) };
}

/** A crop is measured on the turned page, so its sides move along with the page. */
function turned(pick: PagePick, by: number): PagePick {
  let { crop } = pick;
  for (let quarter = 0; crop && quarter < by / 90; quarter++) {
    crop = { top: crop.left, right: crop.top, bottom: crop.right, left: crop.bottom };
  }
  return { ...pick, rotate: (pick.rotate + by) % 360, crop };
}

function crop(doc: Doc, margins: Margins, sizes: Sizes): Doc {
  if (!isValid(margins)) throw new Error('Margins must be zero or more.');
  if (!isCropped(margins)) throw new Error('Set at least one margin above zero.');
  const more = toPoints(margins);
  const picks = doc.picks.map((pick, place) => {
    if (!fits(margins, shownSize(pick, sizes))) {
      throw new Error(`These margins leave too little of page ${place + 1} of ${doc.name}.`);
    }
    return { ...pick, crop: added(pick.crop, more) };
  });
  return { ...doc, picks };
}

const added = (old: Margins | null, more: Margins): Margins =>
  old === null
    ? more
    : {
        top: old.top + more.top,
        right: old.right + more.right,
        bottom: old.bottom + more.bottom,
        left: old.left + more.left,
      };

function shownSize({ file, page, rotate: by, crop: cut }: PagePick, sizes: Sizes): [number, number] {
  const [width, height] = sizes.get(file)?.[page] ?? [0, 0];
  const [across, down] = by % 180 === 0 ? [width, height] : [height, width];
  return cut ? [across - cut.left - cut.right, down - cut.top - cut.bottom] : [across, down];
}

function split(doc: Doc, size: number | null): Doc[] {
  if (size === null || !Number.isInteger(size) || size < 1) {
    throw new Error('Type how many pages each file gets, 1 or more.');
  }
  if (doc.picks.length <= size) return [doc];
  const docs: Doc[] = [];
  for (let start = 0; start < doc.picks.length; start += size) {
    const picks = doc.picks.slice(start, start + size);
    const label = formatRanges(picks.map((_, i) => start + i));
    docs.push({ name: `${doc.name} ${picks.length === 1 ? 'page' : 'pages'} ${label}`, picks });
  }
  return docs;
}

function limitOf({ mode, amount, unit }: Extract<Settings, { kind: 'compress' }>): number | null {
  if (mode === 'lossless') return null;
  if (amount === null || !(amount > 0)) throw new Error('Type a size above zero.');
  return Math.floor(amount * UNITS[unit]);
}
