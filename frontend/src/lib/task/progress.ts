import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';

import { m } from '#lib/paraglide/messages.js';
import { getLocale } from '#lib/paraglide/runtime.js';
import { pointRole } from './points.js';
import { zoneRole } from './zones.js';

/**
 * Returns a time of the task in local time, such as `12:39:32`, or `12:39` for the style `short`. The format
 * follows the language of the app.
 */
export function taskTimeText(
  { unixMilliseconds }: TaskTime,
  timeStyle: 'medium' | 'short' = 'medium',
): string {
  return new Intl.DateTimeFormat(getLocale(), { timeStyle }).format(unixMilliseconds);
}

/**
 * Returns the time at which the glider reached the point with this ID, or `Not reached` for a skipped point.
 * A skipped point has no time and comes before the next point or before a reached one, but is not the next point.
 * A skipped start is `No start`. All other points have no text.
 *
 * `role` is the role of the point in the task editor. The core can still have another role for it, or not know
 * the point yet. The point then has no text, because a time counts only for its role.
 */
export function pointProgressText(
  { points, target, progress: { reached } }: PublishedTask,
  id: number,
  role: keyof RuleSetZones,
): string | null {
  let index = points.findIndex((point) => point.id === id);
  if (index < 0 || zoneRole(index, points.length) !== role) return null;
  let time = reached[index];
  if (time) return taskTimeText(time);
  let next = points.findIndex((point) => point.id === target);
  let lastReached = reached.findLastIndex((time) => time !== null);
  let isSkipped = index !== next && index < Math.max(next, lastReached);
  if (!isSkipped) return null;
  return role === 'start' ? m.task_no_start() : m.task_not_reached();
}

/** A turnpoint or the finish that the glider reached. */
export type ReachedPoint = {
  /** The index of the point in the route, from 0 for the start. */
  index: number;
  /** The number of points of the task. */
  count: number;
  time: TaskTime;
};

/**
 * Returns the last turnpoint or the finish that the glider reached between two states of the task, or `null`
 * without one.
 *
 * It returns `null` when the pilot opened another task, changed the points or the rules, accepted a start,
 * or selected a point. Such a change can count points that the glider reached earlier.
 */
export function reachedInFlight(before: PublishedTask, after: PublishedTask): ReachedPoint | null {
  let earlier = before.progress.reached;
  let { reached } = after.progress;
  let index = reached.findLastIndex(
    (time, index) => time && time.unixMilliseconds !== earlier[index]?.unixMilliseconds,
  );
  let time = reached[index];
  if (index < 1 || !time || pilotValues(before) !== pilotValues(after)) return null;
  return { index, count: reached.length, time };
}

/** Returns the values of a task that the pilot changes, as a text for a comparison. */
function pilotValues({ id, points, rules, actions }: PublishedTask): string {
  return JSON.stringify([id, points, rules, actions]);
}

/** Returns the message for a reached point, such as `Turnpoint 1 reached` or `Finish 16:20`. */
export function reachedPointText({ index, count, time }: ReachedPoint): string {
  if (index === count - 1) return m.task_finish_reached({ time: taskTimeText(time, 'short') });
  return m.task_point_reached({ point: pointRole(index, count) });
}
