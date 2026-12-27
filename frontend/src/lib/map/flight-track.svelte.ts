import type * as GeoJSON from 'geojson';
import type { WeglideFlightTrack } from '#lib/client/index.js';
import type { RouteLines, RoutePoint } from './flight-route';
import type { AltitudeSample, TrafficPositionSample } from './traffic-trail';

import { untrack } from 'svelte';

import { OPEN_POINTS, routeLines, routePoints } from './flight-route';
import { positionCoordinates } from './ownship';
import { MAX_LINE_MILLISECONDS } from './traffic-trail';

/**
 * The largest distance of the altitude from the average climb of a line, in meters. A smaller value
 * would show circles and gusts as stripes.
 */
const MAX_CLIMB_ERROR_METERS = 15;

/** A line with a weaker climb is a glide. */
const MIN_CLIMB_METERS_PER_SECOND = 0.5;

/** The color strength of the oldest parts. A pale climb would look like a weak climb. */
const OLD_GLIDE_STRENGTH = 0.55;
const OLD_CLIMB_STRENGTH = 0.8;
/** The last hour helps most for the next decision, so the track fades mostly there. */
const FADE_MILLISECONDS = 45 * 60 * 1000;

const MINUTE_MILLISECONDS = 60 * 1000;

type TrackPoint = {
  /** The time on the monotonic clock of the core. */
  milliseconds: number;
  coordinates: [number, number];
  altitudeMeters: number;
};

export type FlightTrackProperties =
  | {
      kind: 'line';
      /** The average climb in m/s. */
      vario: number;
      /** The strength of the color, from 0 for white to 1 for the full color. */
      strength: number;
    }
  /** The straight connection over a time without a known flight path or climb. */
  | { kind: 'gap' };
export type FlightTrackLines = GeoJSON.FeatureCollection<GeoJSON.LineString, FlightTrackProperties>;

/**
 * The positions of a traffic target today. WeGlide knows the positions until the details open, and
 * the traffic reports continue them.
 */
export class FlightTrack {
  /** The fade counts from this time, so that the lines do not change later. */
  #loadedAt: number;
  /** Add this to a time on the clock of WeGlide for the time on the clock of the core. */
  #clockDifference: number;
  #recorded: TrackPoint[][];
  #live = $state.raw<TrafficPositionSample[][]>([]);
  /** The part of the route that the live positions do not change. */
  #recordedRoute: RoutePoint[];
  /** The other points of the route, from the last recorded one on. */
  #liveRoute = $derived.by(() => {
    let parts = [...this.#recorded, ...this.#live];
    return routePoints(parts, Math.max(0, this.#recordedRoute.length - 1));
  });
  #lastMinute = $derived(Math.floor(this.#liveRoute.at(-1)!.milliseconds / MINUTE_MILLISECONDS));

  /** The lines of the positions from WeGlide, which stay the same. */
  readonly recordedLines: FlightTrackLines;
  /** The lines of the positions from the traffic reports. */
  readonly liveLines = $derived.by(() => {
    let end = this.#recorded.at(-1)?.at(-1);
    return this.#lines(this.#live, end);
  });
  /** The lines of the route that stay the same. The route shows the track without its circles. */
  readonly recordedRouteLines: RouteLines;
  /** The lines that continue the route to the last position. */
  readonly liveRouteLines = $derived(routeLines(this.#liveRoute, 1));
  /**
   * The points of the whole route with their Unix time. It changes at most once each minute, because
   * not each report must move the labels on the route.
   */
  readonly route = $derived.by(() => {
    void this.#lastMinute;
    let points = [...this.#recordedRoute.slice(0, -1), ...untrack(() => this.#liveRoute)];
    return points.map((point): RoutePoint => {
      return { ...point, milliseconds: point.milliseconds - this.#clockDifference };
    });
  });

  /** `loadedAt` is the current time on the clock of the core. */
  constructor({ serverUnixMilliseconds, parts }: WeglideFlightTrack, loadedAt: number) {
    let clockDifference = loadedAt - serverUnixMilliseconds;
    this.#loadedAt = loadedAt;
    this.#clockDifference = clockDifference;
    this.#recorded = parts.map((part) =>
      part.map(({ unixMilliseconds, position, altitudeMslMeters }) => ({
        milliseconds: unixMilliseconds + clockDifference,
        coordinates: positionCoordinates(position),
        altitudeMeters: altitudeMslMeters,
      })),
    );
    this.recordedLines = this.#lines(this.#recorded);
    this.#recordedRoute = routePoints(this.#recorded).slice(0, -OPEN_POINTS);
    this.recordedRouteLines = routeLines(this.#recordedRoute, 0);
  }

  /**
   * The altitudes from WeGlide in the parts between the gaps, with the oldest first. They omit the
   * altitudes on an almost steady climb, so the time between two of them can be long.
   */
  get recordedAltitudes(): readonly (readonly AltitudeSample[])[] {
    return this.#recorded;
  }

  /** The coordinates of all positions, with the oldest first. */
  get coordinates(): [number, number][] {
    return [...this.#recorded, ...this.#live].flat().map(({ coordinates }) => coordinates);
  }

  /** Adds the positions that are newer than the track. The oldest sample is first. */
  extend(samples: TrafficPositionSample[]): void {
    let end = (this.#live.at(-1) ?? this.#recorded.at(-1))?.at(-1)?.milliseconds ?? -Infinity;
    let added = samples.filter(({ milliseconds }) => milliseconds > end);
    if (added.length === 0) return;

    let parts = [...this.#live];
    for (let sample of added) {
      let part = parts.at(-1);
      let last = part?.at(-1);
      // Another altitude source can change the altitude by a step, which is not a climb.
      let continues =
        last?.sourceChanges === sample.sourceChanges &&
        sample.milliseconds - last.milliseconds <= MAX_LINE_MILLISECONDS;
      if (part && continues) parts[parts.length - 1] = [...part, sample];
      else parts.push([sample]);
    }
    this.#live = parts;
  }

  /** Returns the lines of the parts, and the gaps between them and after `previous`. */
  #lines(parts: TrackPoint[][], previous?: TrackPoint): FlightTrackLines {
    let features = parts.flatMap((part) => {
      let gap = previous && feature([previous, part[0]!], { kind: 'gap' });
      previous = part.at(-1);
      let lines = part.length > 1 ? climbLines(part).map((line) => this.#climbLine(line)) : [];
      return gap ? [gap, ...lines] : lines;
    });
    return { type: 'FeatureCollection', features };
  }

  #climbLine(line: TrackPoint[]): FlightTrackLines['features'][number] {
    let vario = averageClimb(line);
    let oldest = vario > MIN_CLIMB_METERS_PER_SECOND ? OLD_CLIMB_STRENGTH : OLD_GLIDE_STRENGTH;
    let age = Math.max(0, this.#loadedAt - line.at(-1)!.milliseconds);
    let strength = oldest + (1 - oldest) * Math.exp(-age / FADE_MILLISECONDS);
    return feature(line, { kind: 'line', vario, strength });
  }
}

function feature(
  points: TrackPoint[],
  properties: FlightTrackProperties,
): FlightTrackLines['features'][number] {
  let coordinates = points.map(({ coordinates }) => coordinates);
  return { type: 'Feature', properties, geometry: { type: 'LineString', coordinates } };
}

/** Splits a part into lines with an almost constant climb. Two lines share the point between them. */
function climbLines(points: TrackPoint[]): TrackPoint[][] {
  let start = points[0]!;
  let climb = averageClimb(points);
  let split = 0;
  let largest = MAX_CLIMB_ERROR_METERS;
  for (let [index, { milliseconds, altitudeMeters }] of points.entries()) {
    let seconds = (milliseconds - start.milliseconds) / 1000;
    let error = Math.abs(altitudeMeters - start.altitudeMeters - climb * seconds);
    if (error > largest) [split, largest] = [index, error];
  }
  if (split === 0) return [points];
  return [...climbLines(points.slice(0, split + 1)), ...climbLines(points.slice(split))];
}

function averageClimb(points: TrackPoint[]): number {
  let [first, last] = [points[0]!, points.at(-1)!];
  let seconds = (last.milliseconds - first.milliseconds) / 1000;
  return (last.altitudeMeters - first.altitudeMeters) / seconds;
}
