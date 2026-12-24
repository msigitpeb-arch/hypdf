import type { Pick } from './engine';

export interface PageItem {
  key: number;
  /** `NO_FILE` for an empty page. */
  file: number;
  page: number;
  rotate: number;
  /** Width and height of an empty page in points. */
  blank?: [number, number];
  /** Starts a new file here when saving. */
  cut?: boolean;
}

const NO_FILE = -1;

const MAX_UNDO = 100;
let nextKey = 0;

export const pageItem = (file: number, page: number): PageItem => ({
  key: nextKey++,
  file,
  page,
  rotate: 0,
});

export const blankItem = (blank: [number, number]): PageItem => ({ ...pageItem(NO_FILE, 0), blank });

function toPick({ file, page, rotate, blank }: PageItem): Pick {
  if (!blank) return { file, page, rotate, crop: null };
  return { blank: rotate % 180 === 0 ? blank : [blank[1], blank[0]] };
}

/** An ordered list of pages with a selection, undo and redo. */
export class PageList {
  items = $state.raw<PageItem[]>([]);
  selected = $state.raw<ReadonlySet<number>>(new Set());
  #history = $state.raw<PageItem[][]>([]);
  #undone = $state.raw<PageItem[][]>([]);
  #anchor: number | null = null;

  get canUndo() {
    return this.#history.length > 0;
  }

  get canRedo() {
    return this.#undone.length > 0;
  }

  get picks(): Pick[] {
    return this.items.map(toPick);
  }

  get selectedPicks(): Pick[] {
    return this.items.filter((item) => this.selected.has(item.key)).map(toPick);
  }

  /** The pages of each file to save; a cut before the first page has no effect. */
  get parts(): Pick[][] {
    const parts: Pick[][] = [];
    for (const item of this.items) {
      const last = parts.at(-1);
      if (last && !item.cut) last.push(toPick(item));
      else parts.push([toPick(item)]);
    }
    return parts;
  }

  reset(items: PageItem[]) {
    this.items = items;
    this.selected = new Set();
    this.#history = [];
    this.#undone = [];
    this.#anchor = null;
  }

  append(items: PageItem[]) {
    this.#change([...this.items, ...items]);
  }

  /** The last selected page, or the last page of all. */
  get insertAfter(): PageItem | undefined {
    return this.items.findLast((item) => this.selected.has(item.key)) ?? this.items.at(-1);
  }

  insert(items: PageItem[]) {
    const place = this.items.findLastIndex((item) => item === this.insertAfter) + 1;
    this.#change(this.items.toSpliced(place, 0, ...items));
  }

  /** Marks where a new file starts, or takes the marks away if all pages have one. */
  toggleCut(keys: ReadonlySet<number>) {
    const cut = this.items.some((item) => keys.has(item.key) && !item.cut);
    this.#change(this.items.map((item) => (keys.has(item.key) ? { ...item, cut } : item)));
  }

  reverse() {
    this.#change(this.items.toReversed());
  }

  /** The selection if it includes `key`, otherwise only that page. */
  affected(key: number): ReadonlySet<number> {
    return this.selected.has(key) ? this.selected : new Set([key]);
  }

  toggle(key: number, extend: boolean) {
    const next = new Set(this.selected);
    const from = this.items.findIndex((item) => item.key === this.#anchor);
    const to = this.items.findIndex((item) => item.key === key);
    if (extend && from >= 0) {
      const range = this.items.slice(Math.min(from, to), Math.max(from, to) + 1);
      range.forEach((item) => next.add(item.key));
    } else {
      if (!next.delete(key)) next.add(key);
      this.#anchor = key;
    }
    this.selected = next;
  }

  selectAll() {
    this.selected = new Set(this.items.map((item) => item.key));
  }

  selectNone() {
    this.selected = new Set();
  }

  /** Moves pages so that they start before the item now at `index`. */
  move(keys: ReadonlySet<number>, index: number) {
    const moved = this.items.filter((item) => keys.has(item.key));
    const stays = (item: PageItem) => !keys.has(item.key);
    const before = this.items.slice(0, index).filter(stays);
    const next = [...before, ...moved, ...this.items.slice(index).filter(stays)];
    if (next.some((item, i) => item !== this.items[i])) this.#change(next);
  }

  /** Moves pages one place towards the start or the end. */
  shift(keys: ReadonlySet<number>, step: -1 | 1) {
    const places = this.items.flatMap((item, i) => (keys.has(item.key) ? [i] : []));
    const first = places[0];
    const last = places.at(-1);
    if (first === undefined || last === undefined) return;
    this.move(keys, Math.max(0, step < 0 ? first - 1 : last + 2));
  }

  duplicate(keys: ReadonlySet<number>) {
    this.#change(
      this.items.flatMap((item) => (keys.has(item.key) ? [item, { ...item, key: nextKey++, cut: false }] : [item])),
    );
  }

  rotate(keys: ReadonlySet<number>, by: 90 | 270 = 90) {
    const turn = (item: PageItem) => ({ ...item, rotate: (item.rotate + by) % 360 });
    this.#change(this.items.map((item) => (keys.has(item.key) ? turn(item) : item)));
  }

  remove(keys: ReadonlySet<number>) {
    this.#change(this.items.filter((item) => !keys.has(item.key)));
    this.selected = new Set([...this.selected].filter((key) => !keys.has(key)));
  }

  undo() {
    const previous = this.#history.at(-1);
    if (!previous) return;
    this.#history = this.#history.slice(0, -1);
    this.#undone = [...this.#undone, this.items];
    this.#show(previous);
  }

  redo() {
    const next = this.#undone.at(-1);
    if (!next) return;
    this.#undone = this.#undone.slice(0, -1);
    this.#history = [...this.#history, this.items];
    this.#show(next);
  }

  #show(items: PageItem[]) {
    this.items = items;
    const present = new Set(items.map((item) => item.key));
    this.selected = new Set([...this.selected].filter((key) => present.has(key)));
  }

  #change(next: PageItem[]) {
    this.#history = [...this.#history.slice(1 - MAX_UNDO), this.items];
    this.#undone = [];
    this.items = next;
  }
}
