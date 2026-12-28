import { formatSize, plural } from './format';
import type { RecentEntry, RecentFile } from './history-engine';
import { toolCategory, type ToolId } from './tools';

const DAY_MS = 86_400_000;

const TOOL_VERBS: Partial<Record<ToolId, string>> = {
  sign: 'Signed',
  watermark: 'Watermarked',
  edit: 'Edited',
  numbers: 'Page numbers added',
  header: 'Header and footer added',
  crop: 'Cropped',
  ocr: 'Text recognized',
  organize: 'Pages organized',
  extract: 'Pages extracted',
  delete: 'Pages deleted',
  protect: 'Password added',
  unlock: 'Password removed',
  multi: 'Pages arranged',
  workflow: 'Workflow run',
};

export type RecentFilter =
  | 'all'
  | 'edit'
  | 'organize'
  | 'convert'
  | 'optimize'
  | 'password'
  | 'workflows';

export const RECENT_FILTERS: { id: RecentFilter; label: string }[] = [
  { id: 'all', label: 'All' },
  { id: 'edit', label: 'Edit' },
  { id: 'organize', label: 'Organize Pages' },
  { id: 'convert', label: 'Convert' },
  { id: 'optimize', label: 'Optimize and Adjust' },
  { id: 'password', label: 'Password' },
  { id: 'workflows', label: 'Workflows' },
];

export function describe(entry: RecentEntry): string {
  const size = formatSize(entry.size);
  if (entry.tool === 'merge') {
    const parts = [`Merged from ${plural(entry.sources, 'file')}`];
    if (entry.pages > 0) parts.push(plural(entry.pages, 'page'));
    parts.push(size);
    if (entry.files > 1) parts.push(plural(entry.files, 'file'));
    return parts.join(', ');
  }
  if (entry.tool === 'images') {
    return `Made from ${plural(entry.sources, 'image')}, ${size}`;
  }
  if (entry.tool === 'export') {
    return `Saved as ${plural(entry.images, 'image')}, ${size}`;
  }
  if (entry.tool === 'split') {
    const parts = entry.packed > 0 ? entry.packed : entry.files;
    return `Split into ${plural(parts, 'file')}, ${size}`;
  }
  if (entry.tool === 'compress') {
    if (entry.sourceSize > 0 && entry.size < entry.sourceSize) {
      return `Compressed from ${formatSize(entry.sourceSize)} to ${size}`;
    }
    return `Compressed, ${size}`;
  }
  const verb = TOOL_VERBS[entry.tool] ?? 'Saved';
  const parts = [verb];
  if (entry.pages > 0) parts.push(plural(entry.pages, 'page'));
  parts.push(size);
  if (entry.files > 1) parts.push(plural(entry.files, 'file'));
  return parts.join(', ');
}

export function shortDescription(entry: RecentEntry, now = Date.now()): string {
  if (entry.tool === 'images') return `Made from ${plural(entry.sources, 'image')}`;
  if (entry.tool === 'export') return `Saved as ${plural(entry.images, 'image')}`;
  if (entry.tool === 'split') {
    const parts = entry.packed > 0 ? entry.packed : entry.files;
    return `Split into ${plural(parts, 'file')}`;
  }
  const verb =
    entry.tool === 'merge'
      ? 'Merged'
      : entry.tool === 'compress'
        ? 'Compressed'
        : (TOOL_VERBS[entry.tool] ?? 'Saved');
  return `${verb} ${shortWhen(entry.time, now)}`;
}

function shortWhen(time: number, now: number): string {
  const days = calendarDaysAgo(time, now);
  if (days <= 0) {
    const label = ago(time, now);
    return label === 'Just now' ? 'just now' : label;
  }
  if (days === 1) return 'yesterday';
  return `on ${ago(time, now)}`;
}

function calendarDaysAgo(time: number, now: number): number {
  const today = new Date(now);
  today.setHours(0, 0, 0, 0);
  const target = new Date(time);
  target.setHours(0, 0, 0, 0);
  return Math.round((today.getTime() - target.getTime()) / DAY_MS);
}

export function ago(time: number, now = Date.now()): string {
  const days = calendarDaysAgo(time, now);
  if (days <= 0) {
    const mins = Math.floor(Math.max(0, now - time) / 60_000);
    if (mins < 1) return 'Just now';
    if (mins < 60) return `${mins} min ago`;
    return `${plural(Math.floor(mins / 60), 'hour')} ago`;
  }
  if (days === 1) {
    return new Intl.DateTimeFormat('en-GB', {
      hour: '2-digit',
      minute: '2-digit',
      hour12: false,
    }).format(time);
  }
  if (days < 7) {
    return new Intl.DateTimeFormat('en-GB', { weekday: 'long' }).format(time);
  }
  return new Intl.DateTimeFormat('en-GB', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  }).format(time);
}

export function groupByDay<T extends { time: number }>(
  entries: readonly T[],
  now = Date.now(),
): { label: string; items: T[] }[] {
  const buckets: Record<string, T[]> = {
    Today: [],
    Yesterday: [],
    'Earlier This Week': [],
    Older: [],
  };
  for (const entry of entries) {
    const days = calendarDaysAgo(entry.time, now);
    const label =
      days <= 0
        ? 'Today'
        : days === 1
          ? 'Yesterday'
          : days < 7
            ? 'Earlier This Week'
            : 'Older';
    buckets[label]?.push(entry);
  }
  return Object.entries(buckets)
    .filter(([, items]) => items.length > 0)
    .map(([label, items]) => ({ label, items }));
}

export function matchesFilter(tool: ToolId, filter: RecentFilter): boolean {
  if (filter === 'all') return true;
  if (filter === 'workflows') return tool === 'workflow';
  const category = toolCategory(tool);
  if (filter === 'convert') return category === 'to-pdf' || category === 'from-pdf';
  return category === filter;
}

export function filterRecent(
  entries: readonly RecentFile[],
  filter: RecentFilter,
  query: string,
): RecentFile[] {
  const wanted = query.trim().toLowerCase();
  return entries.filter(
    (entry) =>
      matchesFilter(entry.tool, filter) &&
      (!wanted || entry.name.toLowerCase().includes(wanted)),
  );
}
