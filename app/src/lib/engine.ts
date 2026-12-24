import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { open, save } from '@tauri-apps/plugin-dialog';

export interface OpenedFile {
  id: number;
  name: string;
  size: number;
  /** Displayed width and height of each page in points. */
  pages: [number, number][];
  /** Title and zero-based page of the top-level bookmarks. */
  bookmarks: [string, number][];
  signed: boolean;
  problem: 'locked' | 'unreadable' | null;
}

export interface Margins {
  top: number;
  right: number;
  bottom: number;
  left: number;
}

export interface Pick {
  file: number;
  page: number;
  rotate: number;
  crop: Margins | null;
}

export interface Part {
  name: string;
  picks: Pick[];
}

export interface Report {
  files: { name: string; size: number }[];
  pages: number;
  secondCheck: boolean;
  changedPages: number;
  limitMet: boolean | null;
  result: number | null;
  worst: number[];
  losses: { kind: string; file: string }[];
}

export interface Progress {
  step: 'combine' | 'compress' | 'fit' | 'check' | 'split';
  done: number;
  total: number;
}

export interface CompressOptions {
  file: number;
  limit: number | null;
  zip: boolean;
}

export const openFiles = (paths: string[]) => invoke<OpenedFile[]>('open_files', { paths });
export const arrange = (picks: Pick[], path: string) => invoke<Report>('arrange', { picks, path });
export const split = (parts: Part[], folder: string) => invoke<Report>('split', { parts, folder });
export const compress = (options: CompressOptions, path: string) =>
  invoke<Report>('compress', { ...options, path });
export const cancel = () => invoke<void>('cancel');
export const showResult = (inFolder: boolean) => invoke<void>('show_result', { inFolder });

export const pageUrl = (file: number, page: number, side: number) =>
  convertFileSrc(`page-${file}-${page}-${side}`, 'page');
export const areaUrl = (kind: 'before' | 'after', result: number, page: number) =>
  convertFileSrc(`${kind}-${result}-${page}`, 'page');

export const onProgress = (handler: (progress: Progress) => void): Promise<UnlistenFn> =>
  listen<Progress>('progress', (event) => handler(event.payload));

export type DropState = 'over' | 'none';

export function onDrop(
  hover: (state: DropState) => void,
  drop: (paths: string[]) => void,
): Promise<UnlistenFn> {
  return getCurrentWebview().onDragDropEvent(({ payload }) => {
    hover(payload.type === 'enter' || payload.type === 'over' ? 'over' : 'none');
    if (payload.type === 'drop') drop(payload.paths);
  });
}

export async function choosePdfs(multiple: boolean): Promise<string[]> {
  const chosen = await open({ multiple, filters: [{ name: 'PDF', extensions: ['pdf'] }] });
  if (chosen === null) return [];
  return Array.isArray(chosen) ? chosen : [chosen];
}

export const chooseFolder = () => open({ directory: true, title: 'Save the files in' });

export function chooseTarget(name: string, extension: 'pdf' | 'zip' = 'pdf') {
  const filters = [{ name: extension.toUpperCase(), extensions: [extension] }];
  return save({ defaultPath: `${name}.${extension}`, filters });
}
