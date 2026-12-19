import type * as GeoJSON from 'geojson';
import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
import type { ClimbEstimates } from '#lib/protocol/generated/ClimbEstimates.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { RelativeAltitudeDistance } from '#lib/protocol/generated/RelativeAltitudeDistance.js';
import type { TrafficUpdate } from '#lib/protocol/generated/TrafficUpdate.js';

import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
import { positionCoordinates } from './ownship';
import { thermalClimb } from './traffic';

/** More trails at the same time cause long frames on slow devices. */
const MAX_TRAILS = 100;

const TRAIL_MILLISECONDS = 3 * 60 * 1000;

/**
 * A longer time between two positions is a gap in the trail. A glider flies a
 * circle in 20 to 30 seconds, so a longer line would cut across the circle.
 */
const MAX_LINE_MILLISECONDS = 20 * 1000;

/** Each step of the fade and of the climb starts a new line, so fewer steps make fewer lines. */
const FADE_STEPS = 12;
const CLIMB_STEP_METERS_PER_SECOND = 0.5;

/** The opacity of the oldest part. */
const MIN_OPACITY = 0.25;

type TrailPoint = {
  /** The time on the monotonic clock of the core. */
  milliseconds: number;
  coordinates: [number, number];
  climb: ClimbEstimates | null;
};

type TrafficTrailProperties = {
  /** The rounded climb in m/s, or `null` without a climb in thermals. */
  vario: number | null;
  opacity: number;
};
type TrafficTrailLine = GeoJSON.Feature<GeoJSON.LineString, TrafficTrailProperties>;

/** Returns the targets closer to the ownship than `distance` in meters, with the closest first. */
export function nearestTargets(
  targets: Iterable<PublishedTrafficTarget>,
  ownship: LatLon,
  distance: RelativeAltitudeDistance,
): PublishedTrafficTarget[] {
  return Array.from(targets, (target) => {
    let { distanceMeters } = calculateDistanceAndBearing(ownship, target.position);
    return { target, distanceMeters };
  })
    .filter(({ distanceMeters }) => distanceMeters < distance)
    .sort((a, b) => a.distanceMeters - b.distanceMeters)
    .map(({ target }) => target);
}

/** Keeps the positions of each traffic target for the length of its trail. */
export class TrafficTrails {
  #points = new Map<string, TrailPoint[]>();
  /**
   * The difference between the clock of the core and `performance.now()` at the latest update.
   *
   * It is not constant, because the clocks can behave differently while the device sleeps.
   */
  #clockDifference = 0;
  /** The `performance.now()` at which the clock of the core stopped, or `null` while it runs. */
  #pausedAt: number | null = null;

  /** `receivedAt` is the `performance.now()` at which the frontend received the update. */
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
   * Returns the trails of the first 100 `targets` with a trail at the time `now` of
   * `performance.now()`.
   *
   * Consecutive positions with the same rounded climb and the same step of the fade are one
   * line. This makes the source small, and MapLibre draws no overlap between two positions.
   */
  featureCollection(
    targets: Iterable<PublishedTrafficTarget>,
    method: ClimbAverageMethod,
    now: number,
  ): GeoJSON.FeatureCollection<GeoJSON.LineString, TrafficTrailProperties> {
    let coreNow = (this.#pausedAt ?? now) + this.#clockDifference;
    let trails: TrafficTrailLine[][] = [];
    for (let { id } of targets) {
      if (trails.length === MAX_TRAILS) break;
      let lines = trailLines(this.#points.get(id) ?? [], method, coreNow);
      if (lines.length > 0) trails.push(lines);
    }
    return { type: 'FeatureCollection', features: trails.flat() };
  }

  /** Stops or continues the fade at the time `now` of `performance.now()`. */
  setPaused(paused: boolean, now: number): void {
    if (paused) {
      this.#pausedAt ??= now;
    } else if (this.#pausedAt !== null) {
      this.#clockDifference -= now - this.#pausedAt;
      this.#pausedAt = null;
    }
  }

  #append(target: PublishedTrafficTarget, receivedAt: number): void {
    let milliseconds = target.positionTimeMilliseconds;
    let publishedAt = milliseconds + target.positionAgeSeconds * 1000;
    this.#clockDifference = publishedAt - receivedAt;

    let points = this.#points.get(target.id) ?? [];
    if (points.length > 0 && milliseconds <= points.at(-1)!.milliseconds) return;

    let start = milliseconds - TRAIL_MILLISECONDS;
    points = points.filter((point) => point.milliseconds >= start);
    let coordinates = positionCoordinates(target.position);
    points.push({ milliseconds, coordinates, climb: thermalClimb(target) });
    this.#points.set(target.id, points);
  }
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
