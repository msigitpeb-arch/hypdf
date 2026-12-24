import type { Pick } from './engine';

export interface PageItem {
  key: number;
  file: number;
  page: number;
  rotate: number;
}

const MAX_UNDO = 100;
let nextKey = 0;

export const pageItem = (file: number, page: number): PageItem => ({
  key: nextKey++,
  file,
  page,
  rotate: 0,
});

/** An ordered list of pages with a selection and undo. */
export class PageList {
  items = $state.raw<PageItem[]>([]);
  selected = $state.raw<ReadonlySet<number>>(new Set());
  #history = $state.raw<PageItem[][]>([]);
  #anchor: number | null = null;

  get canUndo() {
    return this.#history.length > 0;
  }

  get picks(): Pick[] {
    return this.items.map(({ file, page, rotate }) => ({ file, page, rotate, crop: null }));
  }

  reset(items: PageItem[]) {
    this.items = items;
    this.selected = new Set();
    this.#history = [];
    this.#anchor = null;
  }

  append(items: PageItem[]) {
    this.#change([...this.items, ...items]);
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
      this.items.flatMap((item) => (keys.has(item.key) ? [item, { ...item, key: nextKey++ }] : [item])),
    );
  }

  rotate(keys: ReadonlySet<number>) {
    const turn = (item: PageItem) => ({ ...item, rotate: (item.rotate + 90) % 360 });
    this.#change(this.items.map((item) => (keys.has(item.key) ? turn(item) : item)));
  }

  remove(keys: ReadonlySet<number>) {
    this.#change(this.items.filter((item) => !keys.has(item.key)));
    this.selected = new Set([...this.selected].filter((key) => !keys.has(key)));
  }

  undo() {
    const previous = this.#history.at(-1);
    if (!previous) return;
    this.items = previous;
    this.#history = this.#history.slice(0, -1);
    const present = new Set(previous.map((item) => item.key));
    this.selected = new Set([...this.selected].filter((key) => present.has(key)));
  }

  #change(next: PageItem[]) {
    this.#history = [...this.#history.slice(1 - MAX_UNDO), this.items];
    this.items = next;
  }
}
