import type { ReplayProfile } from '#lib/client/index.js';

/**
 * Returns the altitude in meters at a time in Unix milliseconds. Between two points, it changes at a
 * constant rate.
 *
 * Returns `null` before the first point and the last altitude after the last point.
 */
export function altitudeAt({ points }: ReplayProfile, unixMilliseconds: number): number | null {
  let next = points.findIndex((point) => point.unixMilliseconds > unixMilliseconds);
  if (next === 0) return null;
  let from = points.at(next === -1 ? -1 : next - 1);
  if (!from || next === -1) return from?.altitudeMeters ?? null;

  let to = points[next];
  let fraction =
    (unixMilliseconds - from.unixMilliseconds) / (to.unixMilliseconds - from.unixMilliseconds);
  return from.altitudeMeters + fraction * (to.altitudeMeters - from.altitudeMeters);
}
