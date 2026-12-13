import type { PublishedAircraftProfiles } from '#lib/protocol/generated/PublishedAircraftProfiles.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

export class AircraftStore {
  /** `null` until the first topic arrives. */
  current = $state.raw<PublishedAircraftProfiles | null>(null);

  apply(topic: Topic): void {
    if (topic.topic === 'aircraft') this.current = topic.value;
  }
}
