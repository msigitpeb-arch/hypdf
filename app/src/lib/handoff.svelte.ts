import type { OpenedFile } from './engine';

let pending: OpenedFile[] = [];

export function handOff(files: readonly OpenedFile[]) {
  pending = [...files];
}

export function takeHandedOff(): OpenedFile[] {
  const files = pending;
  pending = [];
  return files;
}
