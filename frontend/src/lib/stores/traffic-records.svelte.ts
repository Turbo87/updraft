import type { Topic } from '#lib/protocol/generated/Topic.js';
import type { TrafficRecords } from '#lib/protocol/generated/TrafficRecords.js';

/** The data that the pilot saved for traffic targets, such as the colors of the buddies. */
export class TrafficRecordsStore {
  current = $state.raw<TrafficRecords>({});

  apply(topic: Topic): void {
    if (topic.topic === 'trafficRecords') this.current = topic.value;
  }
}
