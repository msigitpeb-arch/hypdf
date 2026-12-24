import { askToDiscard, findUpdate, installUpdate, type NewVersion } from './engine';
import { route } from './route.svelte';

const POSTPONED = 'update-postponed';
const HOUR = 60 * 60 * 1000;
const CHECK_AGAIN = 6 * HOUR;
const REMIND_AGAIN = 24 * HOUR;

/** Finds and downloads new versions. Only the user installs them. */
class Updates {
  /** The version that is downloaded and can be installed. */
  ready = $state.raw<NewVersion | null>(null);
  installing = $state(false);
  error = $state('');
  #due = $state(false);
  #asked = $state(false);
  #busy = false;

  /** On tool pages the card would cover the main button, so there it opens only when asked for. */
  open = $derived(this.ready !== null && (this.#asked || (this.#due && route.tool === null)));

  /** Without internet nothing happens until the connection is back. */
  start() {
    addEventListener('online', () => void this.#find());
    setInterval(() => void this.#find(), CHECK_AGAIN);
    void this.#find();
  }

  show() {
    this.#asked = true;
  }

  /** Hides the card for a day. The button in the header stays. */
  postpone() {
    this.#asked = this.#due = false;
    this.error = '';
    if (this.ready) {
      const until = Date.now() + REMIND_AGAIN;
      localStorage.setItem(POSTPONED, JSON.stringify({ version: this.ready.version, until }));
    }
  }

  async install() {
    this.error = '';
    if (route.tool !== null && !(await askToDiscard())) return;
    this.installing = true;
    try {
      await installUpdate();
    } catch (error) {
      this.error = String(error);
    } finally {
      this.installing = false;
    }
  }

  async #find() {
    if (this.#busy) return;
    this.#busy = true;
    try {
      if (!this.ready) this.ready = await findUpdate();
      if (this.ready && !isPostponed(this.ready.version)) this.#due = true;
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
