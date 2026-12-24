import { cancel, onProgress, type Progress, type Report } from './engine';

const CANCELLED = 'cancelled';

/** A running job of one tool and what came out of it. */
export class Job {
  running = $state(false);
  progress = $state.raw<Progress | null>(null);
  report = $state.raw<Report | null>(null);
  error = $state('');

  /** `choose` asks where to save; nothing happens if the user closes that dialog. */
  async run(choose: () => Promise<string | null>, work: (target: string) => Promise<Report>) {
    this.error = '';
    try {
      const target = await choose();
      if (target === null) return;
      this.running = true;
      const stop = await onProgress((progress) => this.#follow(progress));
      try {
        this.report = await work(target);
      } finally {
        stop();
      }
    } catch (error) {
      if (error !== CANCELLED) this.error = String(error);
    } finally {
      this.running = false;
      this.progress = null;
    }
  }

  cancel() {
    void cancel();
  }

  /** Reports come from several threads and can arrive out of order. */
  #follow(next: Progress) {
    const now = this.progress;
    if (now?.file === next.file && now.step === next.step && now.done > next.done) return;
    this.progress = next;
  }
}
