import { askToDiscard, downloadUpdate, findUpdate, installUpdate, type NewVersion } from './engine';
import { route } from './route.svelte';

const POSTPONED = 'update-postponed';
const HOUR = 60 * 60 * 1000;
const CHECK_AGAIN = 6 * HOUR;
const REMIND_AGAIN = 24 * HOUR;

type Stage = 'found' | 'downloading' | 'ready' | 'installing';

/** Finds new versions. Only the user downloads and installs them. */
class Updates {
  version = $state.raw<NewVersion | null>(null);
  stage = $state<Stage>('found');
  /** Bytes that have arrived, and how many there are. */
  arrived = $state.raw<[number, number | null]>([0, null]);
  error = $state('');
  #due = $state(false);
  #asked = $state(false);
  #busy = false;

  /** On tool pages the card would cover the main button, so there it opens only when asked for. */
  open = $derived(this.version !== null && (this.#asked || (this.#due && route.tool === null)));

  /** Without internet nothing happens until the connection is back. */
  start() {
    addEventListener('online', () => void this.#find());
    setInterval(() => void this.#find(), CHECK_AGAIN);
    void this.#find();
  }

  show() {
    this.#asked = true;
  }

  /** Hides the card, for a day unless a download is running. The button in the header stays. */
  postpone() {
    this.#asked = this.#due = false;
    this.error = '';
    if (this.version && this.stage !== 'downloading') {
      const until = Date.now() + REMIND_AGAIN;
      localStorage.setItem(POSTPONED, JSON.stringify({ version: this.version.version, until }));
    }
  }

  async download() {
    this.error = '';
    this.arrived = [0, null];
    this.stage = 'downloading';
    try {
      await downloadUpdate((bytes) => (this.arrived = bytes));
      this.stage = 'ready';
    } catch (error) {
      console.error('The update was not downloaded:', error);
      this.error = 'The download failed. Check your connection and try again.';
      this.stage = 'found';
    }
    this.#due = true;
  }

  /** The app closes and opens again as the new version. */
  async restart() {
    this.error = '';
    if (route.tool !== null && !(await askToDiscard())) return;
    this.stage = 'installing';
    try {
      await installUpdate();
    } catch (error) {
      this.error = String(error);
      this.stage = 'ready';
    }
  }

  async #find() {
    if (this.#busy) return;
    this.#busy = true;
    try {
      if (!this.version) this.version = await findUpdate();
      if (this.version && !isPostponed(this.version.version)) this.#due = true;
    } catch (error) {
      console.info('No update check:', error);
    } finally {
      this.#busy = false;
    }
  }
}

function isPostponed(version: string): boolean {
  const saved = localStorage.getItem(POSTPONED);
  if (!saved) return false;
  const postponed: { version: string; until: number } = JSON.parse(saved);
  return postponed.version === version && Date.now() < postponed.until;
}

export const updates = new Updates();
