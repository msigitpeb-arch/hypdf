const KB = 1024;
export const UNITS = { KB, MB: KB * KB } as const;
export type Unit = keyof typeof UNITS;

/** Rounded down, so a file just under a limit never reads as if it reached it. */
export function formatSize(bytes: number): string {
  if (bytes < KB) return `${bytes} bytes`;
  if (bytes < UNITS.MB) return `${Math.floor(bytes / KB)} KB`;
  return `${(Math.floor((bytes / UNITS.MB) * 100) / 100).toFixed(2)} MB`;
}

export const plural = (count: number, noun: string) => `${count} ${noun}${count === 1 ? '' : 's'}`;

export const baseName = (name: string) => name.replace(/\.pdf$/i, '');

/** Characters and endings Windows does not allow in file names. */
export function safeName(text: string): string {
  const cleaned = text.replace(/[<>:"/\\|?*\u0000-\u001f]/g, ' ').replace(/\s+/g, ' ');
  return cleaned.trim().slice(0, 80).replace(/[. ]+$/, '');
}
