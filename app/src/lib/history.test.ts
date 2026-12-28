import { describe as testSuite, expect, it } from 'vitest';
import type { RecentEntry, RecentFile } from './history-engine';
import { ago, describe, filterRecent, groupByDay, shortDescription } from './history';

const MB = 1024 * 1024;
const KB = 1024;

function entry(overrides: Partial<RecentEntry> = {}): RecentEntry {
  return {
    id: 1,
    tool: 'sign',
    time: 1_700_000_000_000,
    path: 'C:\\docs\\out.pdf',
    files: 1,
    size: Math.round(1.2 * MB) + 4096,
    sources: 1,
    sourceSize: 2 * MB,
    pages: 8,
    images: 0,
    packed: 0,
    ...overrides,
  };
}

testSuite('describe', () => {
  it('formats standard single-file tools with pages and size', () => {
    expect(describe(entry({ tool: 'sign', pages: 8, size: Math.round(1.25 * MB) }))).toBe(
      'Signed, 8 pages, 1.25 MB',
    );
    expect(describe(entry({ tool: 'watermark', pages: 0, size: 512 * KB }))).toBe(
      'Watermarked, 512 KB',
    );
    expect(describe(entry({ tool: 'header', pages: 1, size: 200 * KB }))).toBe(
      'Header and footer added, 1 page, 200 KB',
    );
  });

  it('adds file count when more than one file is saved', () => {
    expect(describe(entry({ tool: 'multi', pages: 10, size: 2 * MB, files: 3 }))).toBe(
      'Pages arranged, 10 pages, 2.00 MB, 3 files',
    );
  });

  it('formats merge, images, export, split, and compress', () => {
    expect(describe(entry({ tool: 'merge', sources: 5, pages: 112, size: 18 * MB }))).toBe(
      'Merged from 5 files, 112 pages, 18.00 MB',
    );
    expect(describe(entry({ tool: 'images', sources: 2, size: 840 * KB }))).toBe(
      'Made from 2 images, 840 KB',
    );
    expect(describe(entry({ tool: 'export', images: 12, size: 14 * MB }))).toBe(
      'Saved as 12 images, 14.00 MB',
    );
    expect(describe(entry({ tool: 'export', images: 1, size: 500 * KB }))).toBe(
      'Saved as 1 image, 500 KB',
    );
    expect(describe(entry({ tool: 'split', files: 4, packed: 0, size: 3 * MB }))).toBe(
      'Split into 4 files, 3.00 MB',
    );
    expect(describe(entry({ tool: 'split', files: 1, packed: 4, size: 3 * MB }))).toBe(
      'Split into 4 files, 3.00 MB',
    );
    expect(describe(entry({ tool: 'compress', sourceSize: 18 * MB, size: 9 * MB }))).toBe(
      'Compressed from 18.00 MB to 9.00 MB',
    );
    expect(describe(entry({ tool: 'compress', sourceSize: 9 * MB, size: 10 * MB }))).toBe(
      'Compressed, 10.00 MB',
    );
  });
});

testSuite('ago and shortDescription', () => {
  const now = new Date(2026, 11, 28, 14, 30, 0).getTime();

  it('formats relative times for today, yesterday, week, and older', () => {
    expect(ago(now - 20_000, now)).toBe('Just now');
    expect(ago(now - 12 * 60_000, now)).toBe('12 min ago');
    expect(ago(now - 60 * 60_000, now)).toBe('1 hour ago');
    expect(ago(now - 3 * 3_600_000, now)).toBe('3 hours ago');

    const yesterday = new Date(2026, 11, 27, 16, 45, 0).getTime();
    expect(ago(yesterday, now)).toBe('16:45');

    const wednesday = new Date(2026, 11, 23, 10, 0, 0).getTime();
    expect(ago(wednesday, now)).toBe('Wednesday');

    const older = new Date(2026, 10, 12, 10, 0, 0).getTime();
    expect(ago(older, now)).toBe('12 Nov 2026');
  });

  it('formats sidebar short descriptions', () => {
    expect(shortDescription(entry({ tool: 'extract', time: now - 20_000 }), now)).toBe(
      'Pages extracted just now',
    );
    expect(shortDescription(entry({ tool: 'sign', time: now - 12 * 60_000 }), now)).toBe(
      'Signed 12 min ago',
    );
    expect(shortDescription(entry({ tool: 'merge', time: now - 3_600_000 }), now)).toBe(
      'Merged 1 hour ago',
    );
    const yesterday = new Date(2026, 11, 27, 16, 45, 0).getTime();
    expect(shortDescription(entry({ tool: 'watermark', time: yesterday }), now)).toBe(
      'Watermarked yesterday',
    );
    const friday = new Date(2026, 11, 25, 10, 0, 0).getTime();
    expect(shortDescription(entry({ tool: 'merge', time: friday }), now)).toBe(
      'Merged on Friday',
    );
    const older = new Date(2026, 11, 12, 10, 0, 0).getTime();
    expect(shortDescription(entry({ tool: 'merge', time: older }), now)).toBe(
      'Merged on 12 Dec 2026',
    );
    expect(shortDescription(entry({ tool: 'images', sources: 2, time: now - 3_600_000 }), now)).toBe(
      'Made from 2 images',
    );
  });
});

testSuite('groupByDay', () => {
  it('groups by local calendar day rather than 24-hour steps', () => {
    const now = new Date(2026, 11, 28, 1, 0, 0).getTime();
    const lateYesterday = new Date(2026, 11, 27, 23, 50, 0).getTime();
    const earlierToday = new Date(2026, 11, 28, 0, 15, 0).getTime();
    const threeDaysAgo = new Date(2026, 11, 25, 12, 0, 0).getTime();
    const tenDaysAgo = new Date(2026, 11, 18, 12, 0, 0).getTime();

    const groups = groupByDay(
      [
        entry({ id: 1, time: earlierToday }),
        entry({ id: 2, time: lateYesterday }),
        entry({ id: 3, time: threeDaysAgo }),
        entry({ id: 4, time: tenDaysAgo }),
      ],
      now,
    );
    expect(groups.map((g) => g.label)).toEqual([
      'Today',
      'Yesterday',
      'Earlier This Week',
      'Older',
    ]);
    expect(groups[1]?.items[0]?.id).toBe(2);
  });
});

testSuite('filterRecent', () => {
  const sample: RecentFile[] = [
    { ...entry({ id: 1, tool: 'sign' }), missing: false, name: 'Contract_Signed.pdf' },
    { ...entry({ id: 2, tool: 'images' }), missing: false, name: 'Receipt_Scan.pdf' },
    { ...entry({ id: 3, tool: 'export' }), missing: false, name: 'Pages.zip' },
    { ...entry({ id: 4, tool: 'workflow' }), missing: false, name: 'Batch.pdf' },
  ];

  it('filters by category and case-insensitive file name search', () => {
    expect(filterRecent(sample, 'convert', '').map((f) => f.id)).toEqual([2, 3]);
    expect(filterRecent(sample, 'workflows', '').map((f) => f.id)).toEqual([4]);
    expect(filterRecent(sample, 'all', 'SCAN').map((f) => f.id)).toEqual([2]);
  });
});
