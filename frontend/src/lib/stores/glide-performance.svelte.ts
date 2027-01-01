import type { PublishedGlidePerformance } from '#lib/protocol/generated/PublishedGlidePerformance.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

export class GlidePerformanceStore {
  current = $state.raw<PublishedGlidePerformance>({
    macCready: 1,
    macCreadySource: 'climbs',
    bugs: 0,
    water: [],
    dump: null,
    speedToFlyMetersPerSecond: null,
    glideRatio: null,
    wingLoadingKilogramsPerSquareMeter: null,
  });

  apply(topic: Topic): void {
    if (topic.topic === 'glidePerformance') this.current = topic.value;
  }
}
