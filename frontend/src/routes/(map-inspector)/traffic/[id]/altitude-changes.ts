import type { AltitudeSample, TrafficAltitudeSample } from '#lib/map/traffic-trail.js';

import { NEUTRAL_CLIMB_METERS_PER_SECOND } from '#lib/map/traffic.js';
import { splitAtGaps } from './altitude-graph';

/** A climb or a glide. The sink of an aircraft that does not climb in thermals is a descent. */
export type AltitudeChange = {
  /** The start and the end in milliseconds on the clock of the altitudes. */
  from: number;
  to: number;
  /** The gain of a climb. A glide has a negative value. */
  meters: number;
};

const TOLERANCE_METERS = 50;
const MIN_MILLISECONDS = 20 * 1000;

/** The limit for the climb or sink to a single altitude and back. */
const MAX_METERS_PER_SECOND = 20;

/** A longer time without an altitude can hide a complete climb or glide. */
const MAX_GAP_MILLISECONDS = 60 * 1000;

/**
 * Finds the climbs and the glides in altitudes with the oldest first. Level flight is in neither.
 *
 * A climb counts when the altitude gets more than 50 m ahead of a steady climb of 0.3 m/s. It ends
 * when the altitude falls more than 50 m behind it. A glide has the same rule with sink. The slow
 * climb as the reference keeps level flight before and after a climb out of its average. A change of
 * the altitude source always ends both.
 *
 * This rule is a basic heuristic. Its limits come from the traffic of one day and from 66 recorded
 * flights, so check them again when more debug recordings are available.
 */
export function altitudeChanges(samples: readonly TrafficAltitudeSample[]): AltitudeChange[] {
  return splitAtGaps(samples, MAX_GAP_MILLISECONDS)
    .map(withoutOutliers)
    .flatMap((part) => [...changesInDirection(part, 1), ...changesInDirection(part, -1)])
    .filter(({ from, to }) => to - from >= MIN_MILLISECONDS)
    .sort((a, b) => a.from - b.from);
}

/**
 * Removes each single altitude with an impossible climb or sink to it and back. A target can report
 * such a wrong altitude.
 */
function withoutOutliers(part: AltitudeSample[]): AltitudeSample[] {
  return part.filter((sample, index) => {
    let neighbors = [part[index - 1], part[index + 1]].filter((it) => it !== undefined);
    let rates = neighbors.map(({ milliseconds, altitudeMeters }) => {
      let seconds = Math.abs(sample.milliseconds - milliseconds) / 1000;
      return (sample.altitudeMeters - altitudeMeters) / seconds;
    });
    let isAbove = rates.every((rate) => rate > MAX_METERS_PER_SECOND);
    let isBelow = rates.every((rate) => rate < -MAX_METERS_PER_SECOND);
    return !isAbove && !isBelow;
  });
}

function changesInDirection(part: AltitudeSample[], direction: 1 | -1): AltitudeChange[] {
  // The altitude compared to the steady climb or sink. It rises while the aircraft is faster.
  let leads = part.map(
    ({ milliseconds, altitudeMeters }) =>
      direction * altitudeMeters - (NEUTRAL_CLIMB_METERS_PER_SECOND * milliseconds) / 1000,
  );
  let changes: AltitudeChange[] = [];
  let start = 0;
  let peak = 0;
  // The step after the last altitude ends the current change.
  for (let index = 1; index <= part.length; index++) {
    let lead = leads[index] ?? -Infinity;
    if (lead > leads[peak]!) {
      peak = index;
    } else if (lead <= leads[start]! || leads[peak]! - lead > TOLERANCE_METERS) {
      if (leads[peak]! - leads[start]! > TOLERANCE_METERS) {
        let [first, last] = [part[start]!, part[peak]!];
        let meters = last.altitudeMeters - first.altitudeMeters;
        changes.push({ from: first.milliseconds, to: last.milliseconds, meters });
      }
      start = peak = index;
    }
  }
  return changes;
}
