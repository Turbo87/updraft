import type { Navigation } from '#lib/protocol/generated/Navigation.js';
import type { PinnedTarget } from '#lib/protocol/generated/PinnedTarget.js';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { RecentTarget } from '#lib/protocol/generated/RecentTarget.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';

/** The zone of each role until the first topic arrives, which has the zones of the rule set. */
const NO_ZONE: Zone = { type: 'cylinder', radiusMeters: 0 };

export class NavigationStore {
  task = $state.raw<PublishedTask>({
    points: [],
    nextId: 0,
    target: null,
    progress: { reached: 0, start: null, finish: null },
    zones: { start: NO_ZONE, turnpoint: NO_ZONE, finish: NO_ZONE },
  });
  taskSaveFailed = $state(false);
  recents = $state.raw<RecentTarget[]>([]);
  pins = $state.raw<PinnedTarget[]>([]);
  current = $state.raw<Navigation | null>(null);
  apply(topic: Topic): void {
    if (topic.topic === 'taskSaveFailed') this.taskSaveFailed = topic.value;
    if (topic.topic === 'task') this.task = topic.value;
    if (topic.topic === 'recentTargets') this.recents = topic.value;
    if (topic.topic === 'pinnedTargets') this.pins = topic.value;
    if (topic.topic === 'navigation') this.current = topic.value;
  }
}
