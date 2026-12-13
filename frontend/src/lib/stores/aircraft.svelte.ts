import type { AircraftProfiles } from '#lib/protocol/generated/AircraftProfiles.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

export class AircraftStore {
  /** `null` until the first topic arrives. */
  current = $state.raw<AircraftProfiles | null>(null);

  apply(topic: Topic): void {
    if (topic.topic === 'aircraft') this.current = topic.value;
  }
}
