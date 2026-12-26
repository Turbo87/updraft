import { m } from '#lib/paraglide/messages.js';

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
