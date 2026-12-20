import type { PublishedAircraftProfiles } from '#lib/protocol/generated/PublishedAircraftProfiles.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

export class AircraftStore {
  /** `null` until the first topic arrives. */
  current = $state.raw<PublishedAircraftProfiles | null>(null);

  /** `false` only when the active aircraft is known to have no engine. */
  get hasEngine(): boolean {
    let active = this.current?.aircraft.find(({ id }) => id === this.current?.activeAircraftId);
    return active?.engine?.type !== 'none';
  }

  apply(topic: Topic): void {
    if (topic.topic === 'aircraft') this.current = topic.value;
  }
}
