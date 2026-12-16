/** Returns the time as minutes and seconds, for example "4:30". */
export function formatDumpTime(timeSeconds: number): string {
  return `${Math.floor(timeSeconds / 60)}:${String(timeSeconds % 60).padStart(2, '0')}`;
}

/**
 * Returns the remaining time of a dump as minutes and seconds, rounded up to full seconds.
 */
export function formatRemainingDumpTime(seconds: number): string {
  // The core subtracts the water in steps, so a full second can be slightly too high.
  return formatDumpTime(Math.ceil(Number(seconds.toFixed(3))));
}

/**
 * Puts the digits of a typed text into the form "4:30". The last two digits are the seconds, because
 * the number keyboard of many phones has no colon. The result is empty without a digit above zero.
 */
export function completeDumpTime(text: string): string {
  // Five digits are enough for each dump time.
  let digits = text.replace(/\D/g, '').replace(/^0+/, '').slice(0, 5);
  if (!digits) return '';
  digits = digits.padStart(3, '0');
  return `${digits.slice(0, -2)}:${digits.slice(-2)}`;
}

/**
 * Returns the seconds of a text from `completeDumpTime()`, or `null` if it is empty. The seconds of
 * the text can be above 59, so "0:90" is 90 seconds.
 */
export function parseDumpTime(text: string): number | null {
  if (!text) return null;
  let [minutes, seconds] = text.split(':');
  return Number(minutes) * 60 + Number(seconds);
}
