import type { OpenReplayError, ReplayProfile, UpdraftClient } from '#lib/client/index.js';
import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

import { openReplayError } from '#lib/client/index.js';

/** A replay that the app opens, after the pilot has selected the file. */
export type ReplayOpening = {
  fileName: string;
  /** The reason why the app could not use the file. */
  error: OpenReplayError | null;
};

type ReplayClient = Pick<
  UpdraftClient,
  'openReplay' | 'replayDebugRecording' | 'replayIgcLog' | 'cancelReplay' | 'getReplayProfile'
>;

export class ReplayStore {
  #client: ReplayClient;
  /** Identifies the latest call of `#open()`, because an earlier one can complete later. */
  #attempt = 0;
  /** Identifies the latest call of `loadProfile()`. */
  #profileLoad = 0;

  /** The shown replay, or `null` in normal mode. */
  current = $state.raw<ReplayStatus | null>(null);
  /** The altitudes of the shown replay, or `null` until the page has loaded them. */
  profile = $state.raw<ReplayProfile | null>(null);
  opening = $state.raw<ReplayOpening | null>(null);

  constructor(client: ReplayClient) {
    this.#client = client;
  }

  apply(topic: Topic): void {
    if (topic.topic === 'replay') this.current = topic.value;
  }

  /** Loads the altitudes of the shown replay. Call this once for each new mode. */
  async loadProfile(): Promise<void> {
    let load = ++this.#profileLoad;
    this.profile = null;
    if (!this.current) return;
    try {
      let profile = await this.#client.getReplayProfile();
      if (load === this.#profileLoad) this.profile = profile;
    } catch (error) {
      if (load === this.#profileLoad) console.warn('Could not load the replay profile', error);
    }
  }

  /** Opens the system file picker and then the selected file. */
  open(): Promise<void> {
    return this.#open((onReading) => this.#client.openReplay(onReading));
  }

  openDebugRecording(name: string): Promise<void> {
    return this.#open((onReading) => {
      onReading(name);
      return this.#client.replayDebugRecording(name);
    });
  }

  openIgcLog(name: string): Promise<void> {
    return this.#open((onReading) => {
      onReading(name);
      return this.#client.replayIgcLog(name);
    });
  }

  async #open(request: ReplayClient['openReplay']): Promise<void> {
    let attempt = ++this.#attempt;
    let fileName = '';
    let opening: ReplayOpening | null = null;
    this.opening = null;
    try {
      await request((name) => {
        fileName = name;
        if (attempt === this.#attempt) this.opening = { fileName, error: null };
      });
    } catch (error) {
      console.warn('Could not open the replay', error);
      opening = { fileName, error: openReplayError(error) };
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
