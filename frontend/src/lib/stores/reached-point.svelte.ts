import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';
import type { ReachedPoint } from '#lib/task/progress.js';

import { reachedInFlight } from '#lib/task/progress.js';

/** The time for which a reached point shows, in milliseconds. */
const SHOW_TIME = 10_000;

/** The turnpoint or the finish that the glider reached in the last 10 seconds. */
export class ReachedPointStore {
  current = $state.raw<ReachedPoint | null>(null);
  /** The last published task, or `null` when the next one can contain points that are not new. */
  #task: PublishedTask | null = null;
  /**
   * The speed from the last `taskValues` topic. The core sends this topic before the `task` topic of the same
   * change.
   */
  #taskSpeed: number | null = null;
  #timer: ReturnType<typeof setTimeout> | undefined;

  /**
   * Removes the point. Call this before the topics of a new mode and of a seek, because the points of their
   * task are not new.
   */
  clear(): void {
    this.current = null;
    this.#task = null;
  }

  apply(topic: Topic): void {
    if (topic.topic === 'taskValues') {
      this.#taskSpeed = topic.value.timing?.speedMetersPerSecond ?? null;
    }
    if (topic.topic !== 'task') return;
    let point = this.#task && reachedInFlight(this.#task, topic.value, this.#taskSpeed);
    this.#task = topic.value;
    if (!point) return;
    this.current = point;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => (this.current = null), SHOW_TIME);
  }
}
