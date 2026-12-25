import type { AltitudeSample } from '#lib/map/traffic-trail.js';

import { HISTORY_MILLISECONDS, MAX_LINE_MILLISECONDS } from '#lib/map/traffic-trail.js';

/** The lengths of time that the graph can show. */
const WINDOWS_MILLISECONDS = [2 * 60 * 1000, 5 * 60 * 1000, HISTORY_MILLISECONDS];

/** Returns the shortest window in milliseconds that contains an altitude of this age. */
export function graphWindow(oldestMilliseconds: number): number {
  return (
    WINDOWS_MILLISECONDS.find((window) => window >= oldestMilliseconds) ?? HISTORY_MILLISECONDS
  );
}

/**
 * Splits altitudes into parts without a gap.
 *
 * A gap is a time without an altitude of more than `maxMilliseconds`. The default is 20 seconds, as
 * in the traffic trails. A change of the altitude source is also a gap, because it can move the
 * altitude by a step.
 */
export function splitAtGaps<Sample extends AltitudeSample & { sourceChanges?: number }>(
  samples: readonly Sample[],
  maxMilliseconds = MAX_LINE_MILLISECONDS,
): Sample[][] {
  let parts: Sample[][] = [];
  let previous: Sample | undefined;
  for (let sample of samples) {
    let continues =
      previous &&
      sample.milliseconds - previous.milliseconds <= maxMilliseconds &&
      sample.sourceChanges === previous.sourceChanges;
    if (continues) parts.at(-1)!.push(sample);
    else parts.push([sample]);
    previous = sample;
  }
  return parts;
}

/**
 * The time before and after an altitude that gives its climb. Together, they cover one turn. Without
 * other altitudes in this time, the altitudes beside it give the climb.
 */
const HALF_TURN_MILLISECONDS = 13 * 1000;

export type ClimbSample = AltitudeSample & {
  /** The average climb around the time of the altitude, in m/s. */
  climb: number;
};

/**
 * Adds the climb to each altitude of a part without a gap.
 *
 * The climb comes from the altitudes before and after, so its color belongs to the slope of the
 * line. The climb estimates of the core only know the altitudes before, so they are some seconds
 * late.
 */
export function withClimb(part: readonly AltitudeSample[]): ClimbSample[] {
  let first = 0;
  let last = 0;
  return part.map((sample, index) => {
    let { milliseconds, altitudeMeters } = sample;
    while (milliseconds - part[first]!.milliseconds > HALF_TURN_MILLISECONDS) first++;
    let end = milliseconds + HALF_TURN_MILLISECONDS;
    while (last + 1 < part.length && part[last + 1]!.milliseconds <= end) last++;

    let alone = first === last;
    let from = part[alone ? Math.max(index - 1, 0) : first]!;
    let to = part[alone ? Math.min(index + 1, part.length - 1) : last]!;
    let duration = to.milliseconds - from.milliseconds;
    let change = to.altitudeMeters - from.altitudeMeters;
    return { milliseconds, altitudeMeters, climb: duration ? (change / duration) * 1000 : 0 };
  });
}
