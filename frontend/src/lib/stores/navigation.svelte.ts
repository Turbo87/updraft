import type { Navigation } from '#lib/protocol/generated/Navigation.js';
import type { OtherTask } from '#lib/protocol/generated/OtherTask.js';
import type { PinnedTarget } from '#lib/protocol/generated/PinnedTarget.js';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { RecentTarget } from '#lib/protocol/generated/RecentTarget.js';
import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';
import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';

/** The zone of each role until the first topic arrives, which has the zones of the rule set. */
const NO_ZONE: Zone = {
  style: 'symmetrical',
  r1Meters: 0,
  a1Degrees: 180,
  r2Meters: 0,
  a2Degrees: 0,
  a12Degrees: 0,
  line: false,
  distanceToEdge: false,
};

export class NavigationStore {
  task = $state.raw<PublishedTask>({
    id: '',
    points: [],
    rules: { ruleSet: 'racing', minimumMinutes: 180 },
    nextId: 0,
    target: null,
    progress: { reached: [] },
    zones: { start: NO_ZONE, turnpoint: NO_ZONE, finish: NO_ZONE },
    atTakeoff: null,
  });
  /** The tasks that are not open, in any order. */
  otherTasks = $state.raw<OtherTask[]>([]);
  taskSaveFailed = $state(false);
  taskValues = $state.raw<TaskValues>({
    route: [],
    manualTargets: [],
    distanceMeters: null,
    remainingDistance: null,
    arrival: null,
    lastStart: null,
    aboveMaximumStartHeightMeters: null,
    aboveMaximumStartSpeedMetersPerSecond: null,
    belowMinimumFinishHeightMeters: null,
    timing: null,
  });
  /** The start that the pilot can accept or ignore. */
  detectedStart = $state.raw<TaskTime | null>(null);
  recents = $state.raw<RecentTarget[]>([]);
  pins = $state.raw<PinnedTarget[]>([]);
  current = $state.raw<Navigation | null>(null);
  apply(topic: Topic): void {
    if (topic.topic === 'taskSaveFailed') this.taskSaveFailed = topic.value;
    if (topic.topic === 'taskValues') this.taskValues = topic.value;
    if (topic.topic === 'detectedStart') this.detectedStart = topic.value;
    if (topic.topic === 'task') this.task = topic.value;
    if (topic.topic === 'otherTasks') this.otherTasks = topic.value;
    if (topic.topic === 'recentTargets') this.recents = topic.value;
    if (topic.topic === 'pinnedTargets') this.pins = topic.value;
    if (topic.topic === 'navigation') this.current = topic.value;
  }
}
