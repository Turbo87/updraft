import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { areAtSamePlace } from '#lib/navigation-target.js';
import { m } from '#lib/paraglide/messages.js';

/** Tells whether a task has at least three points, and its start and finish are at the same place. */
export function isClosed(points: TaskPoint[]): boolean {
  return points.length >= 3 && areAtSamePlace(points[0].target, points.at(-1)!.target);
}

/** Returns the role of the point with this index in a task with `count` points. */
export function pointRole(index: number, count: number): string {
  if (index === 0) return m.task_start();
  return index === count - 1 ? m.task_finish() : m.task_turnpoint({ number: index });
}

/** Returns the short text of `pointRole()` that fits in a circle, such as `S` or `1`. */
export function pointSymbol(index: number, count: number): string {
  if (index === 0) return m.task_start_symbol();
  return index === count - 1 ? m.task_finish_symbol() : `${index}`;
}
