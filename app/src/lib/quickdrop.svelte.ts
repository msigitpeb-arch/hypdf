import { choosePdfOrImage, openFiles, type OpenedFile } from './engine';
import {
  complaints,
  fittingTools,
  MIXED_KINDS_MESSAGE,
  sortPaths,
  usableFiles,
  type DropKind,
} from './fit';
import { handOff } from './handoff.svelte';
import { enter } from './route.svelte';
import type { ToolId } from './tools';

class QuickDropStore {
  files = $state.raw<OpenedFile[]>([]);
  kind = $state<DropKind | null>(null);
  loading = $state(false);
  messages = $state.raw<string[]>([]);
  focusChooseOnClear = false;
  private generation = 0;

  readonly fitting = $derived<ToolId[]>(
    this.kind ? fittingTools(this.files, this.kind) : [],
  );

  clear() {
    this.generation += 1;
    this.files = [];
    this.kind = null;
    this.loading = false;
    this.messages = [];
    this.focusChooseOnClear = false;
  }

  async choose() {
    if (this.loading) return;
    const paths = await choosePdfOrImage();
    if (paths.length === 0) return;
    await this.add(paths);
  }

  async add(paths: readonly string[]) {
    if (paths.length === 0 || this.loading) return;
    const { pdfs, images, others } = sortPaths(paths);
    if (pdfs.length > 0 && images.length > 0) {
      this.messages = [MIXED_KINDS_MESSAGE];
      return;
    }
    if (pdfs.length === 0 && images.length === 0) {
      this.messages = complaints([], others, 'pdf');
      return;
    }
    const incomingKind: DropKind = pdfs.length > 0 ? 'pdf' : 'image';
    if (this.files.length > 0 && this.kind !== incomingKind) {
      this.messages = [MIXED_KINDS_MESSAGE];
      return;
    }
    await this.openBatch(pdfs.length > 0 ? pdfs : images, others, incomingKind);
  }

  private async openBatch(
    paths: readonly string[],
    others: readonly string[],
    incomingKind: DropKind,
  ) {
    const gen = this.generation;
    this.loading = true;
    this.messages = [];
    try {
      const opened = await openFiles([...paths], incomingKind === 'image');
      if (gen !== this.generation) return;
      const combined = [...this.files, ...opened];
      const usable = usableFiles(combined, incomingKind);
      if (usable.length > 0) {
        this.files = usable;
        this.kind = incomingKind;
      }
      this.messages = complaints(
        usable.length > 0 ? combined : opened,
        others,
        incomingKind,
      );
    } catch (reason) {
      if (gen !== this.generation) return;
      this.messages = [String(reason)];
    } finally {
      if (gen === this.generation) this.loading = false;
    }
  }
}

export const quickDrop = new QuickDropStore();

export function openFromHome(id: ToolId) {
  if (quickDrop.files.length > 0 && quickDrop.fitting.includes(id)) {
    handOff(quickDrop.files);
  } else {
    handOff([]);
  }
  quickDrop.clear();
  enter(id);
}
