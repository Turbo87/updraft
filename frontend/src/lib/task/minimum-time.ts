/** The limits of the core for the minimum time of an AAT in minutes. */
export const MIN_MINIMUM_TIME = 15;
export const MAX_MINIMUM_TIME = 720;

/** Returns a number of minutes as hours and minutes, such as `3:00`. */
export function formatMinimumTime(minutes: number): string {
  return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, '0')}`;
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
