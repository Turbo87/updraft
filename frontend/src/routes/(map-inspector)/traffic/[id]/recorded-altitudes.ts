import type {
  AltitudeSample,
  ReceivedAltitude,
  TrafficAltitudeSample,
} from '#lib/map/traffic-trail.js';

import { HISTORY_MILLISECONDS } from '#lib/map/traffic-trail.js';

const INTERVAL_MILLISECONDS = 1000;

/**
 * Returns the altitudes from a flight track in the 10 minutes before the first received altitude,
 * with the oldest first.
 *
 * `parts` are the parts of the track without a gap. The track omits the altitudes on an almost
 * steady climb, so this adds them again at intervals of at most 1 second. Otherwise, the time between
 * two recorded ones would look like a gap.
 *
 * WeGlide Live sends the same altitudes that WeGlide records. An altitude from another source can
 * differ by a step, so the result then counts as another altitude source than `first`.
 */
export function recordedAltitudes(
  parts: readonly (readonly AltitudeSample[])[],
  first: ReceivedAltitude,
): TrafficAltitudeSample[] {
  let end = first.milliseconds;
  let start = end - HISTORY_MILLISECONDS;
  let sourceChanges = first.source === 'ogn' ? first.sourceChanges : first.sourceChanges - 1;
  return parts
    .flatMap(withOmittedAltitudes)
    .filter(({ milliseconds }) => milliseconds >= start && milliseconds < end)
    .map((sample) => ({ ...sample, sourceChanges }));
}

function withOmittedAltitudes(part: readonly AltitudeSample[]): AltitudeSample[] {
  return part.flatMap((to, index) => {
    let from = part[index - 1];
    if (!from) return to;
    let duration = to.milliseconds - from.milliseconds;
    let change = to.altitudeMeters - from.altitudeMeters;
    let count = Math.ceil(duration / INTERVAL_MILLISECONDS);
    return Array.from({ length: count }, (_, step) => {
      let share = (step + 1) / count;
      return {
        milliseconds: from.milliseconds + share * duration,
        altitudeMeters: from.altitudeMeters + share * change,
      };
    });
  });
}
