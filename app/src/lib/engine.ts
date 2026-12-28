import { Channel, convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { ask, open, save } from '@tauri-apps/plugin-dialog';
import { IMAGE_EXTENSIONS } from './fit';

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

export interface PagePick {
  file: number;
  page: number;
  rotate: number;
  crop: Margins | null;
}

/** A page of an open file, or an empty page of this width and height in points. */
export type Pick = PagePick | { blank: [number, number] };

export interface Part {
  name: string;
  picks: Pick[];
}

/** In points from the top left of the displayed page. */
export type Point = [number, number];
/** Top left, top right, bottom left and bottom right corner, as the text reads. */
export type Corners = [Point, Point, Point, Point];
export type Rgb = [number, number, number];
export type Anchor = 'left' | 'centre' | 'right';

export interface Bounds {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

export interface TextLine {
  text: string;
  corners: Corners;
}

export type Change = { page: number } & (
  | { kind: 'text'; line: number; text: string; anchor: Anchor }
  | { kind: 'highlight' | 'underline' | 'strikeOut'; areas: Corners[]; colour: Rgb }
  | { kind: 'rectangle'; area: Bounds; width: number; colour: Rgb }
  | { kind: 'pen'; strokes: Point[][]; width: number; colour: Rgb }
  | { kind: 'note'; area: Bounds; text: string; size: number; colour: Rgb }
  | { kind: 'picture'; area: Bounds; picture: number }
  | {
      kind: 'running';
      edge: 'top' | 'bottom';
      anchor: Anchor;
      text: string;
      size: number;
      distance: number;
    }
  | {
      kind: 'watermark';
      text: string;
      diagonal: boolean;
      size: number;
      opacity: number;
      colour: Rgb;
    }
);

export interface Report {
  files: { name: string; size: number }[];
  pages: number;
  /** Pages saved as images. */
  images: number;
  secondCheck: boolean;
  changedPages: number;
  editedPages: number;
  /** Zero-based pages where a header, footer or number is on top of something. */
  covered: number[];
  /** Scans whose text can now be found. */
  readPages: number;
  /** Pages left out because they had text already. */
  hadText: number;
  /** Zero-based pages that could not be read well. */
  unclear: number[];
  limitMet: boolean | null;
  /** Bytes of text, fonts, charts and logos in a file that misses the limit. */
  kept: number;
  /** Whether small text in scans may be hard to read. */
  blurry: boolean;
  /** How many PDFs the saved zip holds, if it was made from parts. */
  packed: number;
  worst: { result: number; page: number; file: string | null }[];
  losses: { kind: string; file: string }[];
}

export interface Progress {
  step: 'combine' | 'compress' | 'fit' | 'check' | 'draw' | 'read';
  done: number;
  total: number;
  /** Which of several files is being made, counted from 1. */
  file: number;
  files: number;
}

/** A preset, or the largest size in bytes. */
export type Compression = 'hyper' | 'small' | 'medium' | 'lossless' | { limit: number };

export interface Order {
  parts: Part[];
  /** One PDF, a folder with a PDF for each part, or a zip with all of them. */
  target: 'file' | 'folder' | 'zip';
  compression?: Compression | null;
}

export interface CompressOptions {
  file: number;
  compression: Compression;
  zip: boolean;
}

export type ImageFormat = 'jpg' | 'png';

export interface ImageExport {
  file: number;
  pages: number[];
  /** Without extension. Empty if the path is the only image. */
  names: string[];
  format: ImageFormat;
  dpi: number;
}

export type Paper = 'a4' | 'letter' | 'image';

export const openFiles = (paths: string[], images: boolean) =>
  invoke<OpenedFile[]>('open_files', { paths, images });
export const produce = ({ parts, target, compression = null }: Order, path: string) =>
  invoke<Report>('produce', { parts, target, compression, path });
export const arrange = (picks: Pick[], path: string) =>
  produce({ parts: [{ name: '', picks }], target: 'file' }, path);
export const compress = ({ file, compression, zip }: CompressOptions, path: string) =>
  invoke<Report>('compress', { file, compression, zip, path });
export const textLines = (file: number, page: number) =>
  invoke<TextLine[]>('text_lines', { file, page });
export const selectText = (file: number, page: number, from: Point, to: Point) =>
  invoke<Corners[]>('select_text', { file, page, from, to });
export const previewEdits = (file: number, page: number, side: number, changes: Change[]) =>
  invoke<ArrayBuffer>('preview_edits', { file, page, side, changes });
export const edit = (file: number, changes: Change[], path: string) =>
  invoke<Report>('edit', { file, changes, path });
/** Hands a JPEG or PNG to the engine, which answers with its number. */
export const addPicture = (bytes: Uint8Array) => invoke<number>('add_picture', bytes);
export const imagesToPdf = (
  items: readonly { file: number; rotate: number }[],
  paper: Paper,
  margin: number,
  path: string,
) => {
  const images = items.map(({ file, rotate }) => ({ file, rotate }));
  return invoke<Report>('images_to_pdf', { images, paper, margin, path });
};
/** Makes the text of scans searchable. */
export const recognise = (file: number, pages: number[], path: string) =>
  invoke<Report>('recognise', { file, pages, path });
export const exportImages = (images: ImageExport, path: string) =>
  invoke<Report>('export_images', { images, path });
export const protect = (file: number, password: string, path: string) =>
  invoke<Report>('protect', { file, password, path });
export const unlock = (file: number, password: string, path: string) =>
  invoke<Report>('unlock', { file, password, path });
/** Fails with an explanation if the password does not open the file. */
export const checkPassword = (file: number, password: string) =>
  invoke<void>('check_password', { file, password });
export interface NewVersion {
  version: string;
  /** What changed, in Markdown. */
  notes: string;
}
export const findUpdate = () => invoke<NewVersion | null>('find_update');
export const showReleaseNotes = () => invoke<void>('show_release_notes');
/** Reports how many bytes of how many have arrived. */
export function downloadUpdate(arrived: (bytes: [number, number | null]) => void) {
  return invoke<void>('download_update', { arrived: new Channel(arrived) });
}
export const installUpdate = () => invoke<void>('install_update');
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
  hover: (state: DropState, count: number) => void,
  drop: (paths: string[]) => void,
): Promise<UnlistenFn> {
  let count = 0;
  return getCurrentWebview().onDragDropEvent(({ payload }) => {
    if (payload.type === 'enter') {
      count = payload.paths.length;
      hover('over', count);
    } else if (payload.type === 'over') {
      hover('over', count);
    } else {
      count = 0;
      hover('none', 0);
    }
    if (payload.type === 'drop') drop(payload.paths);
  });
}

const PDFS = { name: 'PDF', extensions: ['pdf'] };
const IMAGES = { name: 'JPG and PNG', extensions: [...IMAGE_EXTENSIONS] };
const PDF_OR_IMAGE = { name: 'PDF or image', extensions: ['pdf', ...IMAGE_EXTENSIONS] };

async function pickPaths(
  multiple: boolean,
  filter: { name: string; extensions: string[] },
): Promise<string[]> {
  const chosen = await open({ multiple, filters: [filter] });
  if (chosen === null) return [];
  return Array.isArray(chosen) ? chosen : [chosen];
}

export const chooseFiles = (multiple: boolean, images: boolean) =>
  pickPaths(multiple, images ? IMAGES : PDFS);

export const choosePdfOrImage = () => pickPaths(true, PDF_OR_IMAGE);

export const askToDiscard = () =>
  ask('Your changes to this PDF are not saved.', {
    title: 'Leave without saving?',
    kind: 'warning',
    okLabel: 'Leave',
    cancelLabel: 'Stay',
  });

export const askToReplace = () =>
  ask('The steps in Workflow Builder are not saved.', {
    title: 'Replace them?',
    kind: 'warning',
    okLabel: 'Replace',
    cancelLabel: 'Keep',
  });

export const chooseFolder = () => open({ directory: true, title: 'Save the files in' });

/** Asks for a place that fits the order. */
export const chooseFor = (target: Order['target'], name: string) =>
  target === 'folder' ? chooseFolder() : chooseTarget(name, target === 'zip' ? 'zip' : 'pdf');

export type Theme = 'light' | 'dark';
export const setTheme = (theme: Theme) => invoke<void>('set_theme', { theme });

export function chooseTarget(name: string, extension: 'pdf' | 'zip' | ImageFormat = 'pdf') {
  const filters = [{ name: extension.toUpperCase(), extensions: [extension] }];
  return save({ defaultPath: `${name}.${extension}`, filters });
}
