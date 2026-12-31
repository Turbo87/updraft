import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { RuleSet } from '#lib/protocol/generated/RuleSet.js';
import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { SpeedUnit } from '#lib/protocol/generated/SpeedUnit.js';
import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';
import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';

import { m } from '#lib/paraglide/messages.js';
import { getLocale } from '#lib/paraglide/runtime.js';
import { convertAltitude, convertSpeed } from '#lib/units.js';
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

/** Returns the time since the start of the task, such as `3:53:36`, or `3:53` for the style `short`. */
export function elapsedTimeText(
  elapsedSeconds: number,
  timeStyle: 'medium' | 'short' = 'medium',
): string {
  let twoDigits = (value: number) => String(value).padStart(2, '0');
  let minutes = Math.floor(elapsedSeconds / 60);
  let text = `${Math.floor(minutes / 60)}:${twoDigits(minutes % 60)}`;
  return timeStyle === 'short' ? text : `${text}:${twoDigits(elapsedSeconds % 60)}`;
}

/** Returns a task speed as a whole number in the selected unit, without the unit itself. */
export function taskSpeedText(metersPerSecond: number, unit: SpeedUnit): string {
  return `${Math.round(convertSpeed(metersPerSecond, unit))}`.replace('-', '−');
}

/**
 * Returns the speed that the glider needs for a distance in the time left of an AAT, in the format of
 * `taskSpeedText()`. Returns `null` when no time is left, and when the number has more than three digits.
 */
export function requiredSpeedText(
  meters: number,
  secondsLeft: number,
  unit: SpeedUnit,
): string | null {
  if (secondsLeft <= 0) return null;
  let text = taskSpeedText(meters / secondsLeft, unit);
  return text.length > 3 ? null : text;
}

/**
 * Returns the indexes of the skipped points in the route, from 0 for the start.
 *
 * A skipped point has no time and comes before the next point or before a reached one, but is not the next point.
 */
export function skippedPoints({ points, target, progress: { reached } }: PublishedTask): number[] {
  let next = points.findIndex((point) => point.id === target);
  let lastReached = reached.findLastIndex((time) => time !== null);
  let end = Math.max(next, lastReached);
  return [...points.keys()].filter((index) => index < end && index !== next && !reached[index]);
}

/**
 * Tells whether the task has a result: after the finish, and while the pilot selected a finish that already counts. This
 * finish stays the next point.
 */
export function hasResult({ points, target, progress: { reached } }: PublishedTask): boolean {
  if (points.length < 2) return false;
  return target === null || (target === points.at(-1)?.id && !!reached.at(-1));
}

/**
 * Returns the time at which the glider reached the point with this ID, or `Not reached` for a
 * [skipped point]{@link skippedPoints}. A skipped start is `No start`. All other points have no text.
 *
 * `role` is the role of the point in the task editor. The core can still have another role for it, or not know
 * the point yet. The point then has no text, because a time counts only for its role.
 */
export function pointProgressText(
  task: PublishedTask,
  id: number,
  role: keyof RuleSetZones,
): string | null {
  let { points, progress } = task;
  let index = points.findIndex((point) => point.id === id);
  if (index < 0 || zoneRole(index, points.length) !== role) return null;
  let time = progress.reached[index];
  if (time) return taskTimeText(time);
  if (!skippedPoints(task).includes(index)) return null;
  return role === 'start' ? m.task_no_start() : m.task_not_reached();
}

/**
 * Returns by how much the glider was below the minimum finish height, such as `30 m too low`. This is at least 1
 * in the selected unit.
 */
export function tooLowText(meters: number, unit: AltitudeUnit): string {
  let height = atLeastOne(convertAltitude(meters, unit));
  return m.task_too_low({ height, unit });
}

/** By how much the last start was above the limits of the task, or `null` when it was not. */
export type StartProblems = Pick<
  TaskValues,
  'aboveMaximumStartHeightMeters' | 'aboveMaximumStartSpeedMetersPerSecond'
>;

/**
 * Returns by how much the last start was above each limit of the task, such as `30 m too high` and
 * `12 km/h too fast`. Each value is at least 1 in its unit.
 */
export function startProblemTexts(
  values: StartProblems,
  altitudeUnit: AltitudeUnit,
  speedUnit: SpeedUnit,
): string[] {
  let { aboveMaximumStartHeightMeters: meters } = values;
  let { aboveMaximumStartSpeedMetersPerSecond: metersPerSecond } = values;
  let texts = [];
  if (meters !== null) {
    let height = atLeastOne(convertAltitude(meters, altitudeUnit));
    texts.push(m.task_too_high({ height, unit: altitudeUnit }));
  }
  if (metersPerSecond !== null) {
    let speed = atLeastOne(convertSpeed(metersPerSecond, speedUnit));
    texts.push(m.task_too_fast({ speed, unit: speedUnit }));
  }
  return texts;
}

/** Returns a rounded number. A warning about 0 m would be confusing. */
function atLeastOne(value: number): number {
  return Math.max(Math.round(value), 1);
}

/** A turnpoint, an area, or the finish that the glider reached. */
export type ReachedPoint = {
  /** The index of the point in the route, from 0 for the start. */
  index: number;
  /** The number of points of the task. */
  count: number;
  ruleSet: RuleSet;
  time: TaskTime;
  /**
   * The task speed in meters per second. At the finish, this is the speed of the complete task. `null` without a
   * start, and before the finish of an AAT.
   */
  taskSpeed: number | null;
  /** By how much the glider was below the minimum finish height in meters. `null` when it was not, and before the finish. */
  belowMinimumMeters: number | null;
};

/**
 * Returns the last turnpoint, area, or finish that the glider reached between two states of the task, or `null`
 * without one.
 *
 * It returns `null` when the pilot opened another task, changed the points or the rules, accepted a start,
 * or selected a point. Such a change can count points that the glider reached earlier.
 *
 * `values` are those of the second state, or `null` before the first ones.
 */
export function reachedInFlight(
  before: PublishedTask,
  after: PublishedTask,
  values: TaskValues | null,
): ReachedPoint | null {
  let earlier = before.progress.reached;
  let { reached } = after.progress;
  let index = reached.findLastIndex(
    (time, index) => time && time.unixMilliseconds !== earlier[index]?.unixMilliseconds,
  );
  let time = reached[index];
  if (index < 1 || !time || pilotValues(before) !== pilotValues(after)) return null;
  return {
    index,
    count: reached.length,
    ruleSet: after.rules.ruleSet,
    time,
    taskSpeed: values?.timing?.speedMetersPerSecond ?? null,
    belowMinimumMeters: values?.belowMinimumFinishHeightMeters ?? null,
  };
}

/** Returns the values of a task that the pilot changes, as a text for a comparison. */
function pilotValues({ id, points, rules, actions }: PublishedTask): string {
  return JSON.stringify([id, points, rules, actions]);
}

/**
 * Returns the message for a reached point, such as `Turnpoint 1 reached`, `Area 1 reached`, or
 * `Finish 16:20 · 98 km/h`. Without a task speed, the message for the finish has only the time.
 */
export function reachedPointText(
  { index, count, ruleSet, time, taskSpeed }: ReachedPoint,
  speedUnit: SpeedUnit,
): string {
  if (index < count - 1) return m.task_point_reached({ point: pointRole(index, count, ruleSet) });
  let text = m.task_finish_reached({ time: taskTimeText(time, 'short') });
  return taskSpeed === null
    ? text
    : `${text} · ${taskSpeedText(taskSpeed, speedUnit)} ${speedUnit}`;
}
