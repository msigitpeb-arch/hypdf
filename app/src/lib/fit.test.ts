import { describe, expect, it } from 'vitest';
import type { OpenedFile } from './engine';
import { complaints, dragText, fittingTools, sortPaths } from './fit';
import { TOOLS } from './tools';

function fakeFile(
  name: string,
  problem: OpenedFile['problem'] = null,
): OpenedFile {
  return {
    id: 1,
    name,
    size: 1024,
    pages: problem ? [] : [[595, 842]],
    bookmarks: [],
    signed: false,
    problem,
  };
}

describe('sortPaths', () => {
  it('sorts PDFs, images, and other files case-insensitively', () => {
    const result = sortPaths([
      'C:\\docs\\a.PDF',
      '/tmp/b.jpg',
      'photo.JPEG',
      'camera.JFIF',
      'scan.Png',
      'notes.docx',
      'archive.zip',
    ]);
    expect(result).toEqual({
      pdfs: ['C:\\docs\\a.PDF'],
      images: ['/tmp/b.jpg', 'photo.JPEG', 'camera.JFIF', 'scan.Png'],
      others: ['notes.docx', 'archive.zip'],
    });
  });
});

describe('fittingTools', () => {
  it('returns every pdf tool including merge, multi, and workflow for one PDF', () => {
    const allPdf = [...TOOLS.values()]
      .filter((t) => t.takes.kind === 'pdf')
      .map((t) => t.id);
    const result = fittingTools([fakeFile('one.pdf')], 'pdf');
    expect(result).toEqual(allPdf);
    expect(result).toContain('merge');
    expect(result).toContain('multi');
    expect(result).toContain('workflow');
    expect(result).not.toContain('unlock');
    expect(result).not.toContain('images');
  });

  it('returns only multi-pdf tools for two or more PDFs', () => {
    expect(fittingTools([fakeFile('a.pdf'), fakeFile('b.pdf')], 'pdf')).toEqual([
      'workflow',
      'multi',
      'merge',
    ]);
  });

  it('returns image tool for one or more images', () => {
    expect(fittingTools([fakeFile('a.png')], 'image')).toEqual(['images']);
    expect(fittingTools([fakeFile('a.png'), fakeFile('b.jpg')], 'image')).toEqual(['images']);
  });

  it('returns unlock for exactly one locked PDF and nothing else', () => {
    expect(fittingTools([fakeFile('secret.pdf', 'locked')], 'pdf')).toEqual(['unlock']);
  });

  it('keeps the good PDF usable when paired with a locked PDF', () => {
    const result = fittingTools(
      [fakeFile('secret.pdf', 'locked'), fakeFile('good.pdf')],
      'pdf',
    );
    expect(result).toContain('edit');
    expect(result).toContain('merge');
    expect(result).not.toContain('unlock');
  });

  it('returns no tools when nothing is usable', () => {
    expect(fittingTools([], 'pdf')).toEqual([]);
    expect(fittingTools([fakeFile('bad.pdf', 'unreadable')], 'pdf')).toEqual([]);
    expect(
      fittingTools([fakeFile('a.pdf', 'locked'), fakeFile('b.pdf', 'locked')], 'pdf'),
    ).toEqual([]);
    expect(
      fittingTools([fakeFile('a.pdf', 'locked'), fakeFile('b.pdf', 'unreadable')], 'pdf'),
    ).toEqual([]);
    expect(fittingTools([fakeFile('bad.png', 'unreadable')], 'image')).toEqual([]);
  });
});

describe('complaints', () => {
  it('names locked PDFs when paired with another PDF', () => {
    const result = complaints(
      [fakeFile('secret.pdf', 'locked'), fakeFile('good.pdf')],
      [],
      'pdf',
    );
    expect(result).toEqual([
      'secret.pdf is locked. Remove its password with Unlock PDF, then add it again.',
    ]);
  });

  it('does not complain about a single locked PDF', () => {
    expect(complaints([fakeFile('secret.pdf', 'locked')], [], 'pdf')).toEqual([]);
  });

  it('names unreadable PDFs and images with kind-specific messages', () => {
    expect(complaints([fakeFile('x.pdf', 'unreadable')], [], 'pdf')).toEqual([
      'x.pdf is damaged or not a PDF.',
    ]);
    expect(complaints([fakeFile('x.png', 'unreadable')], [], 'image')).toEqual([
      'x.png is damaged or not an image.',
    ]);
  });

  it('names unsupported file types using the file name', () => {
    expect(complaints([], ['C:\\folder\\x.docx', '/tmp/y.txt'], 'pdf')).toEqual([
      'x.docx is not a PDF or an image.',
      'y.txt is not a PDF or an image.',
    ]);
  });
});

describe('dragText', () => {
  it('formats the drag label with pluralized file count', () => {
    expect(dragText(0)).toBe('Release to add files');
    expect(dragText(1)).toBe('Release to add 1 file');
    expect(dragText(2)).toBe('Release to add 2 files');
  });
});
