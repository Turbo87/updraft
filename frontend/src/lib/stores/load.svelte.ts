import type { PublishedLoad } from '#lib/protocol/generated/PublishedLoad.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

export class LoadStore {
  current = $state.raw<PublishedLoad>({
    secondPerson: null,
    baggage: 0,
    fuelLiters: 0,
    takeoffMass: null,
  });

  apply(topic: Topic): void {
    if (topic.topic === 'load') this.current = topic.value;
  }
}
