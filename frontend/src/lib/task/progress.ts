import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';

import { m } from '#lib/paraglide/messages.js';
import { getLocale } from '#lib/paraglide/runtime.js';
import { zoneRole } from './zones.js';

/** Returns a time of the task in local time, such as `12:39:32`. The format follows the language of the app. */
export function taskTimeText({ unixMilliseconds }: TaskTime): string {
  return new Intl.DateTimeFormat(getLocale(), { timeStyle: 'medium' }).format(unixMilliseconds);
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
