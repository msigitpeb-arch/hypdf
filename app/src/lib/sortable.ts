const START_DISTANCE = 5;
const EDGE = 90;
const SCROLL_STEP = 14;

export interface SortableOptions {
  /** Selector of the part of an item that starts a drag. */
  handle: string;
  axis: 'x' | 'y';
  /** Called while dragging with the place an item would land, then with null. */
  hover: (state: { from: number; to: number } | null) => void;
  move: (from: number, to: number) => void;
}

/** Moves one item so that it lands before the item now at `to`. */
export function moveItem<T>(items: T[], from: number, to: number): T[] {
  const moved = items.slice(from, from + 1);
  const rest = items.filter((_, index) => index !== from);
  return rest.toSpliced(to > from ? to - 1 : to, 0, ...moved);
}

/** Reorders children marked with data-index. Native drag and drop is taken by file drops. */
export const sortable = (options: SortableOptions) => (node: HTMLElement) => {
  let from = -1;
  let to = -1;
  let start = { x: 0, y: 0 };
  let pointer = { x: 0, y: 0 };
  let active = false;
  let frame = 0;

  const indexOf = (target: Element | null) => {
    const item = target?.closest<HTMLElement>('[data-index]');
    return item && node.contains(item) ? { item, index: Number(item.dataset.index) } : null;
  };

  const locate = () => {
    const found = indexOf(document.elementFromPoint(pointer.x, pointer.y));
    if (!found) return;
    const box = found.item.getBoundingClientRect();
    const after =
      options.axis === 'x' ? pointer.x > box.x + box.width / 2 : pointer.y > box.y + box.height / 2;
    to = found.index + (after ? 1 : 0);
    options.hover({ from, to });
  };

  const scroll = () => {
    const step = pointer.y < EDGE ? -SCROLL_STEP : pointer.y > innerHeight - EDGE ? SCROLL_STEP : 0;
    if (step !== 0) {
      scrollBy(0, step);
      locate();
    }
    frame = requestAnimationFrame(scroll);
  };

  const down = (event: PointerEvent) => {
    const target = event.target as Element;
    const found = target.closest(options.handle) ? indexOf(target) : null;
    if (event.button !== 0 || !found) return;
    from = found.index;
    to = from;
    start = { x: event.clientX, y: event.clientY };
    addEventListener('pointermove', drag);
    addEventListener('pointerup', up);
    addEventListener('pointercancel', stop);
    addEventListener('keydown', escape, true);
  };

  const drag = (event: PointerEvent) => {
    pointer = { x: event.clientX, y: event.clientY };
    if (!active) {
      if (Math.hypot(pointer.x - start.x, pointer.y - start.y) < START_DISTANCE) return;
      active = true;
      frame = requestAnimationFrame(scroll);
    }
    locate();
  };

  const up = () => {
    if (active) {
      // The button under the pointer must not also be clicked by the drop.
      const swallow = (click: Event) => click.stopPropagation();
      addEventListener('click', swallow, { capture: true, once: true });
      setTimeout(() => removeEventListener('click', swallow, true));
      options.move(from, to);
    }
    stop();
  };

  const escape = (event: KeyboardEvent) => {
    if (event.key === 'Escape') stop();
  };

  const stop = () => {
    active = false;
    cancelAnimationFrame(frame);
    removeEventListener('pointermove', drag);
    removeEventListener('pointerup', up);
    removeEventListener('pointercancel', stop);
    removeEventListener('keydown', escape, true);
    options.hover(null);
  };

  node.addEventListener('pointerdown', down);
  return () => {
    stop();
    node.removeEventListener('pointerdown', down);
  };
};
