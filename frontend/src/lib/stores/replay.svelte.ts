import type { UpdraftClient } from '#lib/client/index.js';
import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

/** A replay that the app opens, after the pilot has selected the file. */
export type ReplayOpening = {
  fileName: string;
  /** The app could not use the file. */
  failed: boolean;
};

export class ReplayStore {
  #client: Pick<UpdraftClient, 'openReplay' | 'cancelReplay'>;
  /** Identifies the latest call of `open()`, because an earlier one can complete later. */
  #attempt = 0;

  /** The shown replay, or `null` in normal mode. */
  current = $state.raw<ReplayStatus | null>(null);
  opening = $state.raw<ReplayOpening | null>(null);

  constructor(client: Pick<UpdraftClient, 'openReplay' | 'cancelReplay'>) {
    this.#client = client;
  }

  apply(topic: Topic): void {
    if (topic.topic === 'replay') this.current = topic.value;
  }

  /** Opens the system file picker and then the selected file. */
  async open(): Promise<void> {
    let attempt = ++this.#attempt;
    let fileName = '';
    let opening: ReplayOpening | null = null;
    this.opening = null;
    try {
      await this.#client.openReplay((name) => {
        fileName = name;
        if (attempt === this.#attempt) this.opening = { fileName, failed: false };
      });
    } catch (error) {
      console.warn('Could not open the replay', error);
      opening = { fileName, failed: true };
    }
    if (attempt === this.#attempt) this.opening = opening;
  }

  /** Cancels the opening, or hides its error. The shown mode does not change. */
  async cancelOpening(): Promise<void> {
    this.#attempt++;
    this.opening = null;
    try {
      await this.#client.cancelReplay();
    } catch (error) {
      console.warn('Could not cancel the opening of the replay', error);
    }
  }
}
