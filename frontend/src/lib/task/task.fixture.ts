import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';
import type { TaskTiming } from '#lib/protocol/generated/TaskTiming.js';
import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';

import { RACING_RULES, RACING_ZONES } from './zones.fixture.js';

/** The ID of `publishedTaskFixture()`. */
export const TASK_ID = '00000000-0000-4000-8000-000000000001';

/** Returns the open task as the core publishes it, without points and with some other values. */
export function publishedTaskFixture(values: Partial<PublishedTask> = {}): PublishedTask {
  return {
    id: TASK_ID,
    points: [],
    rules: RACING_RULES,
    nextId: 0,
    target: null,
    progress: { reached: [] },
    zones: RACING_ZONES,
    atTakeoff: null,
    ...values,
  };
}

/** Returns the values of a task without points, with some other values. */
export function taskValuesFixture(values: Partial<TaskValues> = {}): TaskValues {
  return {
    route: [],
    manualTargets: [],
    distanceMeters: null,
    remainingDistance: null,
    arrival: null,
    predictedFinish: null,
    lastStart: null,
    aboveMaximumStartHeightMeters: null,
    aboveMaximumStartSpeedMetersPerSecond: null,
    belowMinimumFinishHeightMeters: null,
    timing: null,
    ...values,
  };
}

/** Returns the time since the start and the speeds of a task. A speed is `null` when `values` does not have it. */
export function taskTimingFixture(values: Partial<TaskTiming> = {}): TaskTiming {
  return {
    elapsedSeconds: 0,
    speedMetersPerSecond: null,
    lastHourSpeedMetersPerSecond: null,
    stale: false,
    ...values,
  };
}

/** Returns a time on 20 June 2026 in the time zone of the test. */
export function localTime(hours: number, minutes = 0, seconds = 0): TaskTime {
  return { unixMilliseconds: new Date(2026, 5, 20, hours, minutes, seconds).getTime() };
}
