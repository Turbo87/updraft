import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { OtherTask } from '#lib/protocol/generated/OtherTask.js';

import { m } from '#lib/paraglide/messages.js';
import { getLocale } from '#lib/paraglide/runtime.js';
import { distanceText } from '#lib/task/distance-range.js';
import { shapeText } from '#lib/task/shape.js';
import { pointName } from './free-point';

/** The parts of a task that a row of the list shows. The task has at least one point. */
export type ListedTask = Pick<OtherTask, 'points' | 'rules' | 'zones'>;

/** Returns the tasks with the last edited one first. Tasks without a known time are the last ones. */
export function byLastEdit(tasks: OtherTask[]): OtherTask[] {
  return tasks.toSorted((a, b) => (b.editedAt ?? 0) - (a.editedAt ?? 0));
}

/**
 * Returns the distance and the shape of a task, such as `480 km · Triangle`. A task with one point has
 * neither, so this returns the name of the point.
 */
export function taskTitle({ points, rules, zones }: ListedTask, unit: DistanceUnit): string {
  if (points.length < 2) return pointName(points[0]);
  let { ruleSet } = rules;
  return `${distanceText(points, ruleSet, zones, unit)} · ${shapeText(points, ruleSet)}`;
}

/**
 * Returns the names of the turnpoints. These tell the tasks apart, because most of them start and finish
 * at the same airfield. A task without a turnpoint has the start and the finish instead.
 *
 * Returns `null` for a task with one point, because the title already has its name.
 */
export function turnpointsText({ points }: ListedTask): string | null {
  if (points.length < 2) return null;
  let named = points.length > 2 ? points.slice(1, -1) : points;
  return named.map(pointName).join(', ');
}

/**
 * Returns the local day of `time`, such as `Today` or `Dec 6`, with the year if it is not the present
 * one. Both arguments are in Unix milliseconds.
 */
export function dayText(time: number, now: number): string {
  let day = new Date(now);
  day.setHours(0, 0, 0, 0);
  if (time >= day.getTime()) return m.task_today();
  day.setDate(day.getDate() - 1);
  if (time >= day.getTime()) return m.task_yesterday();

  let isThisYear = new Date(time).getFullYear() === new Date(now).getFullYear();
  return new Intl.DateTimeFormat(getLocale(), {
    day: 'numeric',
    month: 'short',
    ...(!isThisYear && { year: 'numeric' }),
  }).format(time);
}
