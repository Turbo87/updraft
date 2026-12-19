import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

export class ReplayStore {
  /** The shown replay, or `null` in normal mode. */
  current = $state.raw<ReplayStatus | null>(null);

  apply(topic: Topic): void {
    if (topic.topic === 'replay') this.current = topic.value;
  }
}
