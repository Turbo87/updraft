import type { Qnh } from '#lib/protocol/generated/Qnh.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

export class QnhStore {
  /** The QNH in hPa. The default of the core until the first topic arrives. */
  current = $state.raw<Qnh>(1013);

  apply(topic: Topic): void {
    if (topic.topic === 'qnh') this.current = topic.value;
  }
}
