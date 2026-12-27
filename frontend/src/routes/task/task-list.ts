import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { OtherTask } from '#lib/protocol/generated/OtherTask.js';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { TaskId } from '#lib/protocol/generated/TaskId.js';
import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';

import { m } from '#lib/paraglide/messages.js';
import { getLocale } from '#lib/paraglide/runtime.js';
import { distanceText } from '#lib/task/distance-range.js';
import { shapeText } from '#lib/task/shape.js';
import { pointName } from './free-point';

/** The parts of a task that the list shows. The task has at least one point. */
export type ListedTask = Pick<OtherTask, 'id' | 'name' | 'points' | 'rules' | 'zones' | 'editedAt'>;

/**
 * Returns the open task, unless it is empty, and the other ones in any order.
 *
 * `taskEditor` has the points and the rules of the open task with the changes that the core has not published.
 */
export function listedTasks(
  { id, name, zones }: PublishedTask,
  { points, rules }: Pick<TaskEditor, 'points' | 'rules'>,
  others: OtherTask[],
): ListedTask[] {
  // The core publishes the open task and the other ones separately, so a task that opens can be in both.
  let rest = others.filter((other) => other.id !== id);
  return points.length > 0 ? [{ id, name, points, rules, zones }, ...rest] : rest;
}

/** A task from the time before the pilot removed it. */
export type RemovedTask = {
  task: ListedTask;
  /** Whether it was the open task. */
  wasOpen: boolean;
};

/** A row of the list. The pilot can bring back a `removed` task. */
type ListRow = { task: ListedTask; removed: boolean };

/**
 * Returns a row for each of the `tasks` and for each removed one, which keeps its place. The open task comes
 * first, also when the pilot removed it. The last edited one of the others follows, and tasks without a known
 * time are the last ones.
 *
 * `removedTasks` can also have tasks that the core has: before it handles the removal, and after the undo.
 */
export function listRows(
  tasks: ListedTask[],
  openId: TaskId,
  removedTasks: RemovedTask[],
): ListRow[] {
  let missing = removedTasks.filter(({ task }) => !tasks.some(({ id }) => id === task.id));
  let rows = [
    ...tasks.map((task) => ({ task, removed: false, first: task.id === openId })),
    ...missing.map(({ task, wasOpen }) => ({ task, removed: true, first: wasOpen })),
  ];
  return rows.sort(
    (a, b) => Number(b.first) - Number(a.first) || lastEdit(b.task) - lastEdit(a.task),
  );
}

function lastEdit({ editedAt }: Pick<OtherTask, 'editedAt'>): number {
  return editedAt ?? 0;
}

/**
 * Returns the distance and the shape of a task, such as `480 km · Triangle`. A task with one point has
 * neither, so this returns the name of the point.
 */
export function routeText({ points, rules, zones }: ListedTask, unit: DistanceUnit): string {
  if (points.length < 2) return pointName(points[0]);
  let { ruleSet } = rules;
  return `${distanceText(points, ruleSet, zones, unit)} · ${shapeText(points, ruleSet)}`;
}

/** Returns the name of a task, or its `routeText()` when it has none. */
export function taskTitle(task: ListedTask, unit: DistanceUnit): string {
  return task.name ?? routeText(task, unit);
}

/**
 * Returns the names of the turnpoints. These tell the tasks apart, because most of them start and finish
 * at the same airfield. A task without a turnpoint has the start and the finish instead.
 *
 * Returns `null` for a task with one point, because `routeText()` already has its name.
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
