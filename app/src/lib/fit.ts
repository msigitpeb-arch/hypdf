import type { OpenedFile } from './engine';
import { plural } from './format';
import { TOOLS, type ToolId, type ToolTakes } from './tools';

export type DropKind = 'pdf' | 'image';

export const MIXED_KINDS_MESSAGE = 'Open PDFs and images separately.';

export const IMAGE_EXTENSIONS = ['jpg', 'jpeg', 'jfif', 'png'] as const;

export function dragText(count: number): string {
  return count > 0 ? `Release to add ${plural(count, 'file')}` : 'Release to add files';
}

export function sortPaths(paths: readonly string[]): {
  pdfs: string[];
  images: string[];
  others: string[];
} {
  const pdfs: string[] = [];
  const images: string[] = [];
  const others: string[] = [];
  for (const path of paths) {
    const lower = path.toLowerCase();
    if (lower.endsWith('.pdf')) pdfs.push(path);
    else if (IMAGE_EXTENSIONS.some((ext) => lower.endsWith(`.${ext}`))) {
      images.push(path);
    } else others.push(path);
  }
  return { pdfs, images, others };
}

export function usableFiles(files: readonly OpenedFile[], kind: DropKind): OpenedFile[] {
  const good = files.filter((file) => !file.problem);
  if (good.length > 0) return good;
  const first = files[0];
  if (kind === 'pdf' && files.length === 1 && first?.problem === 'locked') {
    return [first];
  }
  return [];
}

function toolsFor(kind: ToolTakes['kind'], many?: boolean): ToolId[] {
  const matching: ToolId[] = [];
  for (const tool of TOOLS.values()) {
    if (tool.takes.kind !== kind) continue;
    if (many !== undefined && tool.takes.many !== many) continue;
    matching.push(tool.id);
  }
  return matching;
}

export function fittingTools(files: readonly OpenedFile[], kind: DropKind): ToolId[] {
  const usable = usableFiles(files, kind);
  if (usable.length === 0) return [];
  if (usable[0]?.problem === 'locked') return toolsFor('locked', false);
  if (kind === 'image') return toolsFor('image', true);
  return usable.length === 1 ? toolsFor('pdf') : toolsFor('pdf', true);
}

export function complaints(
  files: readonly OpenedFile[],
  others: readonly string[],
  kind: DropKind = 'pdf',
): string[] {
  const usable = usableFiles(files, kind);
  const lockedIsUsable = usable.length === 1 && usable[0]?.problem === 'locked';
  const messages: string[] = [];
  for (const file of files) {
    if (!file.problem) continue;
    if (file.problem === 'locked') {
      if (!lockedIsUsable) {
        messages.push(`${file.name} is locked. Remove its password with Unlock PDF, then add it again.`);
      }
      continue;
    }
    messages.push(`${file.name} is damaged or not ${kind === 'image' ? 'an image' : 'a PDF'}.`);
  }
  for (const path of others) {
    const name = path.split(/[/\\]/).pop() || path;
    messages.push(`${name} is not a PDF or an image.`);
  }
  return messages;
}
