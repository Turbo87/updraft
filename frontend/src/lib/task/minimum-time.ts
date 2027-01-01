/** The limits of the core for the minimum time of an AAT in minutes. */
export const MIN_MINIMUM_TIME = 15;
export const MAX_MINIMUM_TIME = 720;

/** Returns a number of minutes as hours and minutes, such as `3:00`. */
export function formatMinimumTime(minutes: number): string {
  return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, '0')}`;
}

/**
 * Returns the part of the minimum time that is left in hours and minutes, such as `1:33`. After the minimum
 * time, it returns the time since then, such as `+0:12`.
 *
 * The time left rounds up to full minutes and the time after it rounds down, so `+0:00` follows `0:01`.
 */
export function timeLeftText(minimumMinutes: number, elapsedSeconds: number): string {
  let minutes = minimumMinutes - elapsedSeconds / 60;
  if (minutes > 0) return formatMinimumTime(Math.ceil(minutes));
  return `+${formatMinimumTime(Math.floor(-minutes))}`;
}

/**
 * Returns by how much a predicted duration is longer or shorter than the minimum time in hours and minutes, such
 * as `+0:08` or `−0:10`.
 *
 * It drops the seconds, so a difference of less than a minute is `+0:00` in both directions.
 */
export function minimumTimeDifferenceText(minimumMinutes: number, durationSeconds: number): string {
  let minutes = Math.trunc((durationSeconds - minimumMinutes * 60) / 60);
  return `${minutes < 0 ? '−' : '+'}${formatMinimumTime(Math.abs(minutes))}`;
}

/**
 * Returns the minutes of a typed time, or `null` when the text is no time or is outside of the limits.
 *
 * One or two digits are hours. More digits also have the minutes, so `230` is the same as `2:30`,
 * because the number keyboard of many phones has no colon.
 */
export function parseMinimumTime(text: string): number | null {
  let match = /^(\d{1,2})(?::?([0-5]\d))?$/.exec(text.trim());
  if (!match) return null;
  let [, hours, minutes = '0'] = match;
  let time = Number(hours) * 60 + Number(minutes);
  return time >= MIN_MINIMUM_TIME && time <= MAX_MINIMUM_TIME ? time : null;
}
