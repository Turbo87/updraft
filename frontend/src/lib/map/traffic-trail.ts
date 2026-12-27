import type * as GeoJSON from 'geojson';
import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
import type { ClimbEstimates } from '#lib/protocol/generated/ClimbEstimates.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficSource } from '#lib/protocol/generated/TrafficSource.js';
import type { TrafficUpdate } from '#lib/protocol/generated/TrafficUpdate.js';

import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
import { positionCoordinates } from './ownship';
import { thermalClimb } from './traffic';

/** More trails at the same time hide the map and cause long frames on slow devices. */
const MAX_TRAILS = 50;

const TRAIL_MILLISECONDS = 3 * 60 * 1000;

/** The time that the history of a target covers before its last position. */
export const HISTORY_MILLISECONDS = 10 * 60 * 1000;

/**
 * The time that the history of the ownship covers. It includes the history of a target that the
 * core removes 1 hour after its last position.
 */
const OWNSHIP_HISTORY_MILLISECONDS = 60 * 60 * 1000 + HISTORY_MILLISECONDS;

/** The instruments change several times per second, so the history omits some altitudes. */
const OWNSHIP_INTERVAL_MILLISECONDS = 1000;

/**
 * A longer time between two positions is a gap in the trail. A glider flies a
 * circle in 20 to 30 seconds, so a longer line would cut across the circle.
 */
export const MAX_LINE_MILLISECONDS = 20 * 1000;

/** Each step of the fade and of the climb starts a new line, so fewer steps make fewer lines. */
const FADE_STEPS = 12;
const CLIMB_STEP_METERS_PER_SECOND = 0.5;

/** The opacity of the oldest part. */
const MIN_OPACITY = 0.25;

/** Multiplies the opacity of the other trails while the details of a target are open. */
const DIMMED_OPACITY = 0.35;

type TrailPoint = {
  /** The time on the monotonic clock of the core. */
  milliseconds: number;
  coordinates: [number, number];
  climb: ClimbEstimates | null;
  altitudeMeters: number | null;
  sourceChanges: number;
  source: TrafficSource;
};

/** The altitude of an aircraft above MSL at a time on the monotonic clock of the core. */
export type AltitudeSample = { milliseconds: number; altitudeMeters: number };

/** An altitude of a traffic target. */
export type TrafficAltitudeSample = AltitudeSample & {
  /** See `PublishedTrafficTarget.altitudeSourceChanges`. */
  sourceChanges: number;
};

/** An altitude from a traffic report. */
export type ReceivedAltitude = TrafficAltitudeSample & {
  /** The source of the report. */
  source: TrafficSource;
};

/** A position of a traffic target with its altitude. */
export type TrafficPositionSample = TrafficAltitudeSample & { coordinates: [number, number] };

type TrafficTrailProperties = {
  /** The rounded climb in m/s, or `null` without a climb in thermals. */
  vario: number | null;
  opacity: number;
};
type TrafficTrailLine = GeoJSON.Feature<GeoJSON.LineString, TrafficTrailProperties>;

/** Returns the targets in the order of their distance to the ownship, with the closest first. */
export function targetsByDistance(
  targets: Iterable<PublishedTrafficTarget>,
  ownship: LatLon,
): PublishedTrafficTarget[] {
  return Array.from(targets, (target) => {
    let { distanceMeters } = calculateDistanceAndBearing(ownship, target.position);
    return { target, distanceMeters };
  })
    .sort((a, b) => a.distanceMeters - b.distanceMeters)
    .map(({ target }) => target);
}

/**
 * Keeps the positions and the altitudes of each traffic target for 10 minutes. The trails show only
 * the last 3 minutes. It also keeps the altitudes of the ownship for a comparison.
 */
export class TrafficTrails {
  #points = new Map<string, TrailPoint[]>();
  /**
   * The difference between the clock of the core and the clock of the caller at the latest update,
   * or `null` before the first target.
   *
   * It is not constant, because the clocks can behave differently while the device sleeps.
   */
  #clockDifference: number | null = null;
  /** The altitudes of the ownship, with the oldest first. */
  readonly ownshipAltitudes: AltitudeSample[] = [];

  /** `receivedAt` is the time at which the frontend received the update, on the clock of `now`. */
  apply(update: TrafficUpdate, receivedAt: number): void {
    if (update.type === 'snapshot') {
      for (let target of update.value) this.#append(target, receivedAt);
      let ids = new Set(update.value.map(({ id }) => id));
      for (let id of this.#points.keys()) if (!ids.has(id)) this.#points.delete(id);
    } else {
      for (let target of update.value.upserts) this.#append(target, receivedAt);
      for (let id of update.value.removed) this.#points.delete(id);
    }
  }

  /**
   * Returns the time on the clock of the core at the time `now` on the clock of the caller. Before the
   * first target, the difference is not known, and the result is `now`.
   */
  coreTime(now: number): number {
    return now + (this.#clockDifference ?? 0);
  }

  /**
   * Returns the trails of the first 50 `targets` with a trail at the time `now` in
   * milliseconds.
   *
   * Consecutive positions with the same rounded climb and the same step of the fade are one
   * line. This makes the source small, and MapLibre draws no overlap between two positions.
   *
   * `openId` is the target with open details. The trails of the other targets are dimmed then,
   * except for targets with a FLARM warning.
   */
  featureCollection(
    targets: Iterable<PublishedTrafficTarget>,
    method: ClimbAverageMethod,
    now: number,
    openId?: string,
  ): GeoJSON.FeatureCollection<GeoJSON.LineString, TrafficTrailProperties> {
    let coreNow = this.coreTime(now);
    let trails: TrafficTrailLine[][] = [];
    for (let { id, alarmLevel } of targets) {
      if (trails.length === MAX_TRAILS) break;
      let lines = trailLines(this.#points.get(id) ?? [], method, coreNow);
      let dimmed = openId !== undefined && id !== openId && alarmLevel === 'none';
      if (dimmed) for (let { properties } of lines) properties.opacity *= DIMMED_OPACITY;
      if (lines.length > 0) trails.push(lines);
    }
    return { type: 'FeatureCollection', features: trails.flat() };
  }

  /**
   * Adds an altitude of the ownship. `receivedAt` is the time at which the frontend received it, on
   * the same clock as in `apply()`. Before the first target, the time on the clock of the core is
   * not known, so the altitude is ignored.
   */
  applyOwnship(altitudeMeters: number, receivedAt: number): void {
    if (this.#clockDifference === null) return;
    let milliseconds = receivedAt + this.#clockDifference;
    let altitudes = this.ownshipAltitudes;
    let distance = milliseconds - (altitudes.at(-1)?.milliseconds ?? -Infinity);
    if (Math.abs(distance) < OWNSHIP_INTERVAL_MILLISECONDS) return;

    // A corrected clock difference can set an earlier time.
    while (altitudes.length > 0 && altitudes.at(-1)!.milliseconds > milliseconds) altitudes.pop();
    altitudes.push({ milliseconds, altitudeMeters });
    removeBefore(altitudes, milliseconds - OWNSHIP_HISTORY_MILLISECONDS);
  }

  /** Returns the known altitudes of a target, with the oldest first. */
  altitudes(id: string): ReceivedAltitude[] {
    let points = this.#points.get(id) ?? [];
    return points.flatMap(({ milliseconds, altitudeMeters, sourceChanges, source }) =>
      altitudeMeters === null ? [] : { milliseconds, altitudeMeters, sourceChanges, source },
    );
  }

  /** Returns the positions of a target with a known altitude, with the oldest first. */
  positions(id: string): TrafficPositionSample[] {
    let points = this.#points.get(id) ?? [];
    return points.flatMap(({ milliseconds, coordinates, altitudeMeters, sourceChanges }) =>
      altitudeMeters === null ? [] : { milliseconds, coordinates, altitudeMeters, sourceChanges },
    );
  }

  #append(target: PublishedTrafficTarget, receivedAt: number): void {
    let milliseconds = target.positionTimeMilliseconds;
    let publishedAt = milliseconds + target.positionAgeSeconds * 1000;
    this.#clockDifference = publishedAt - receivedAt;

    let points = this.#points.get(target.id) ?? [];
    if (points.length > 0 && milliseconds <= points.at(-1)!.milliseconds) return;

    points.push({
      milliseconds,
      coordinates: positionCoordinates(target.position),
      climb: thermalClimb(target),
      altitudeMeters: target.altitudeMslMeters,
      sourceChanges: target.altitudeSourceChanges,
      source: target.source,
    });
    removeBefore(points, milliseconds - HISTORY_MILLISECONDS);
    this.#points.set(target.id, points);
  }
}

/** Removes the samples before `start`. The oldest sample is first. */
function removeBefore(samples: { milliseconds: number }[], start: number): void {
  let count = samples.findIndex(({ milliseconds }) => milliseconds >= start);
  if (count > 0) samples.splice(0, count);
}

function trailLines(
  points: TrailPoint[],
  method: ClimbAverageMethod,
  now: number,
): TrafficTrailLine[] {
  let lines: TrafficTrailLine[] = [];
  let previous: TrailPoint | undefined;
  let line: TrafficTrailLine | undefined;
  for (let point of points) {
    let from = previous;
    previous = point;
    if (!from || now - from.milliseconds > TRAIL_MILLISECONDS) continue;
    if (point.milliseconds - from.milliseconds > MAX_LINE_MILLISECONDS) {
      line = undefined;
      continue;
    }

    let vario = roundedClimb(point.climb?.[method]);
    let opacity = trailOpacity(now - point.milliseconds);
    if (line?.properties.vario !== vario || line.properties.opacity !== opacity) {
      line = {
        type: 'Feature',
        geometry: { type: 'LineString', coordinates: [from.coordinates] },
        properties: { vario, opacity },
      };
      lines.push(line);
    }
    line.geometry.coordinates.push(point.coordinates);
  }
  return lines;
}

function roundedClimb(climb: number | undefined): number | null {
  if (climb === undefined) return null;
  return Math.round(climb / CLIMB_STEP_METERS_PER_SECOND) * CLIMB_STEP_METERS_PER_SECOND;
}

function trailOpacity(age: number): number {
  let step = Math.floor((Math.max(age, 0) / TRAIL_MILLISECONDS) * FADE_STEPS);
  return 1 - ((1 - MIN_OPACITY) * step) / (FADE_STEPS - 1);
}
