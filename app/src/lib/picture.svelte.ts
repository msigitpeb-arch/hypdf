import { pageUrl, previewEdits, type Change } from './engine';

const SIDE = 1800;

/** The drawing of one page, with its unsaved changes. */
export class Picture {
  url = $state('');
  error = $state('');
  #latest = 0;

  /** Keeps the last good drawing if the changes cannot be drawn, and tells whether they can. */
  async show(file: number, page: number, changes: Change[]): Promise<boolean> {
    const request = ++this.#latest;
    this.error = '';
    if (changes.length === 0) {
      this.#replace(pageUrl(file, page, SIDE));
      return true;
    }
    try {
      const jpeg = await previewEdits(file, page, SIDE, changes);
      if (request === this.#latest) {
        this.#replace(URL.createObjectURL(new Blob([jpeg], { type: 'image/jpeg' })));
      }
      return true;
    } catch (error) {
      if (request === this.#latest) this.error = String(error);
      return false;
    }
  }

  clear() {
    this.#latest++;
    this.#replace('');
  }

  #replace(url: string) {
    if (this.url.startsWith('blob:')) URL.revokeObjectURL(this.url);
    this.url = url;
  }
}
