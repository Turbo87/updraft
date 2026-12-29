import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun.js';

import { formatDumpTime } from '#lib/dump-time.js';
import { m } from '#lib/paraglide/messages.js';
import { getLocale } from '#lib/paraglide/runtime.js';

/** Returns a UTC in Unix milliseconds as local time, such as `14:32:05`, or `14:32` for `short`. */
export function formatRunTime(unixMilliseconds: number, timeStyle: 'medium' | 'short'): string {
  return new Intl.DateTimeFormat(getLocale(), { timeStyle }).format(unixMilliseconds);
}

/** Returns the start and the stop, such as `14:32 – 14:36`, or `since 14:32` while the engine runs. */
export function formatRunPeriod({ start, stop }: TrailEngineRun): string {
  let time = formatRunTime(start, 'short');
  return stop === null ? m.engine_run_since({ time }) : `${time} – ${formatRunTime(stop, 'short')}`;
}

/**
 * Returns the duration as minutes and seconds, such as `4:10 min`. While the engine runs, it ends at
 * `now` in Unix milliseconds.
 */
export function formatRunDuration({ start, stop }: TrailEngineRun, now: number): string {
  let seconds = Math.round(((stop ?? now) - start) / 1000);
  return `${formatDumpTime(seconds)} min`;
}
