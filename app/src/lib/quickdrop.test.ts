import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { OpenedFile } from './engine';

const choosePdfOrImageMock = vi.fn<() => Promise<string[]>>();
const openFilesMock = vi.fn<(paths: string[], images: boolean) => Promise<OpenedFile[]>>();

vi.mock('./engine', () => ({
  choosePdfOrImage: () => choosePdfOrImageMock(),
  openFiles: (paths: string[], images: boolean) => openFilesMock(paths, images),
}));

const { quickDrop } = await import('./quickdrop.svelte');

describe('quickDrop store', () => {
  beforeEach(() => {
    quickDrop.clear();
    choosePdfOrImageMock.mockReset();
    openFilesMock.mockReset();
  });

  it('drops a pending add result and resets loading when clear() is called mid-flight', async () => {
    let resolveOpen!: (files: OpenedFile[]) => void;
    openFilesMock.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveOpen = resolve;
        }),
    );

    const adding = quickDrop.add(['C:\\docs\\a.pdf']);
    expect(quickDrop.loading).toBe(true);

    quickDrop.clear();
    expect(quickDrop.loading).toBe(false);
    expect(quickDrop.files).toEqual([]);
    expect(quickDrop.kind).toBeNull();

    resolveOpen([
      {
        id: 1,
        name: 'a.pdf',
        size: 1024,
        pages: [[595, 842]],
        bookmarks: [],
        signed: false,
        problem: null,
      },
    ]);
    await adding;

    expect(quickDrop.files).toEqual([]);
    expect(quickDrop.kind).toBeNull();
    expect(quickDrop.loading).toBe(false);
  });

  it('keeps two messages when two files have the same name in different folders', async () => {
    openFilesMock.mockResolvedValueOnce([
      {
        id: 1,
        name: 'bad.pdf',
        size: 100,
        pages: [],
        bookmarks: [],
        signed: false,
        problem: 'unreadable',
      },
      {
        id: 2,
        name: 'bad.pdf',
        size: 100,
        pages: [],
        bookmarks: [],
        signed: false,
        problem: 'unreadable',
      },
    ]);

    await quickDrop.add(['C:\\one\\bad.pdf', 'C:\\two\\bad.pdf']);

    expect(quickDrop.files).toEqual([]);
    expect(quickDrop.messages).toEqual([
      'bad.pdf is damaged or not a PDF.',
      'bad.pdf is damaged or not a PDF.',
    ]);
  });

  it('opens the file dialog and adds chosen files via choose()', async () => {
    choosePdfOrImageMock.mockResolvedValueOnce(['C:\\docs\\picked.pdf']);
    openFilesMock.mockResolvedValueOnce([
      {
        id: 1,
        name: 'picked.pdf',
        size: 512,
        pages: [[595, 842]],
        bookmarks: [],
        signed: false,
        problem: null,
      },
    ]);

    await quickDrop.choose();

    expect(choosePdfOrImageMock).toHaveBeenCalledTimes(1);
    expect(openFilesMock).toHaveBeenCalledWith(['C:\\docs\\picked.pdf'], false);
    expect(quickDrop.files.map((file) => file.name)).toEqual(['picked.pdf']);
  });

  it('does nothing in choose() when the dialog is cancelled', async () => {
    choosePdfOrImageMock.mockResolvedValueOnce([]);

    await quickDrop.choose();

    expect(openFilesMock).not.toHaveBeenCalled();
    expect(quickDrop.files).toEqual([]);
  });
});
