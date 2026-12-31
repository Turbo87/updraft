import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { SpeedUnit } from '#lib/protocol/generated/SpeedUnit.js';
import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';

import { m } from '#lib/paraglide/messages.js';
import { formatDistance } from '#lib/units.js';
import { formatMinimumTime, timeLeftText } from './minimum-time.js';
import { requiredSpeedText } from './progress.js';

/** A line below a value. */
export type ValueLine = { text: string; caution: boolean };

/** A value with its name. Without a unit, the text is a dash, a time, a duration, or a word. */
export type NamedValue = {
  name: string;
  text: string;
  unit?: string;
  stale?: boolean;
  lines?: ValueLine[];
};

/** Returns a distance, or a dash for `null`. */
export function distanceValue(name: string, meters: number | null, unit: DistanceUnit): NamedValue {
  if (meters === null) return { name, text: '–' };
  return { name, text: formatDistance(meters, unit), unit };
}

export function remainingValue(
  { remainingDistance }: Pick<TaskValues, 'remainingDistance'>,
  unit: DistanceUnit,
): NamedValue {
  let { meters = null, stale } = remainingDistance ?? {};
  return { ...distanceValue(m.task_remaining(), meters, unit), stale };
}

/**
 * Returns the time, the distance, and the required speed for the rest of an AAT, in this order. While the start is the
 * next point, these are the minimum time, the task distance, and the required speed for the complete task.
 */
export function planValues(
  { points, target, rules: { minimumMinutes } }: PublishedTask,
  values: TaskValues,
  distanceUnit: DistanceUnit,
  speedUnit: SpeedUnit,
): [NamedValue, NamedValue, NamedValue] {
  let { distanceMeters, remainingDistance, timing } = values;
  let seconds = minimumMinutes * 60;
  if (target === points[0]?.id) {
    return [
      { name: m.task_minimum_time(), text: formatMinimumTime(minimumMinutes) },
      distanceValue(m.task_distance(), distanceMeters, distanceUnit),
      requiredValue(distanceMeters, seconds, speedUnit),
    ];
  }
  let secondsLeft = timing ? seconds - timing.elapsedSeconds : 0;
  let required = requiredValue(remainingDistance?.meters ?? null, secondsLeft, speedUnit);
  return [
    timeLeftValue(values, minimumMinutes),
    remainingValue(values, distanceUnit),
    { ...required, stale: timing?.stale },
  ];
}

/** Returns the time left of an AAT, or by how much the minimum time is over, such as `Minimum time +0:12`. */
function timeLeftValue({ lastStart, timing }: TaskValues, minimumMinutes: number): NamedValue {
  if (!timing) return { name: m.task_time_left(), text: lastStart ? '–' : m.task_no_start() };
  let { elapsedSeconds, stale } = timing;
  let isOver = elapsedSeconds >= minimumMinutes * 60;
  let name = isOver ? m.task_minimum_time() : m.task_time_left();
  return { name, text: timeLeftText(minimumMinutes, elapsedSeconds), stale };
}

function requiredValue(meters: number | null, secondsLeft: number, unit: SpeedUnit): NamedValue {
  let name = m.task_required_speed();
  let text = meters === null ? null : requiredSpeedText(meters, secondsLeft, unit);
  return text === null ? { name, text: '–' } : { name, text, unit };
}
