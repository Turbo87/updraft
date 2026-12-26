import type * as GeoJSON from 'geojson';
import type { MapPadding } from '#lib/map-padding.js';

import { MercatorCoordinate } from 'maplibre-gl';

import { MAX_FIT_ZOOM } from './fit-bounds';

type TimedPosition = {
  milliseconds: number;
  /** The longitude and the latitude in degrees. */
  coordinates: [number, number];
};

/** A point on a flight track without its circles. */
export type RoutePoint = TimedPosition & {
  /** Whether the flight path is not known at this time, because of a long gap. */
  inGap: boolean;
};

type RouteLineProperties = {
  /** The part of the route at the end of the line, from 0 at its start to 1 at the glider. */
  progress: number;
  /** Whether the line crosses a long gap. */
  inGap: boolean;
};
export type RouteLines = GeoJSON.FeatureCollection<GeoJSON.LineString, RouteLineProperties>;

/**
 * The space between a whole flight and the edges of the visible map area, in CSS pixels. The menu
 * button is at the top.
 */
export const FLIGHT_MARGIN: MapPadding = { top: 84, right: 24, bottom: 24, left: 24 };

/** The positions of a track have no constant time between them, so an average needs samples. */
const SAMPLE_MILLISECONDS = 5 * 1000;
/** The samples before and after each averaged one. They cover more than two circles on each side. */
const AVERAGE_SAMPLES = 12;
const SAMPLES_PER_POINT = 4;

/**
 * A later position changes only this number of points before the end of a route: the points in the
 * reach of two averages, and the end itself.
 */
export const OPEN_POINTS = (2 * AVERAGE_SAMPLES) / SAMPLES_PER_POINT + 1;

/** Shorter gaps are common, and at a low zoom a straight line is close to the flight path. */
const MAX_JOINED_GAP_MILLISECONDS = 5 * 60 * 1000;

/** Each step of the progress starts a new line, so fewer steps make fewer lines. */
const PROGRESS_STEPS = 20;

/**
 * Returns the route of a flight track: a point each 20 seconds, and the last position. An average
 * over time turns circles into their drift. The route has a straight line in the gaps of the track.
 *
 * `parts` are the parts of the track between its gaps, with the oldest first. There is at least one
 * position. The result omits the first `from` points.
 */
export function routePoints(parts: TimedPosition[][], from = 0): RoutePoint[] {
  let firstPoint = Math.max(0, from - OPEN_POINTS);
  let samples = sampleTrack(parts, firstPoint * SAMPLES_PER_POINT);
  // One average leaves a small loop at each climb.
  let route = average(average(samples)).filter((_, index) => index % SAMPLES_PER_POINT === 0);
  let { milliseconds, coordinates } = parts.at(-1)!.at(-1)!;
  return [...route.slice(from - firstPoint), { milliseconds, coordinates, inGap: false }];
}

/** Returns the positions at constant intervals after the start, without the first `skipped` ones. */
function sampleTrack(parts: TimedPosition[][], skipped: number): RoutePoint[] {
  let track = parts.flat();
  let gapEnds = new Set(parts.map(([first]) => first));
  let start = track[0]!.milliseconds;
  let end = track.at(-1)!.milliseconds;
  let samples: RoutePoint[] = [];
  let next = 0;
  let milliseconds = start + skipped * SAMPLE_MILLISECONDS;
  for (; milliseconds < end; milliseconds += SAMPLE_MILLISECONDS) {
    while (track[next]!.milliseconds <= milliseconds) next += 1;
    let [before, after] = [track[next - 1]!, track[next]!];
    let elapsed = milliseconds - before.milliseconds;
    let duration = after.milliseconds - before.milliseconds;
    let [west, south] = before.coordinates;
    let [east, north] = after.coordinates;
    let share = elapsed / duration;
    samples.push({
      milliseconds,
      coordinates: [west + share * (east - west), south + share * (north - south)],
      inGap: elapsed > 0 && gapEnds.has(after) && duration > MAX_JOINED_GAP_MILLISECONDS,
    });
  }
  return samples;
}

/** Averages the coordinates. The average is shorter near both ends, so the first sample stays. */
function average(samples: RoutePoint[]): RoutePoint[] {
  return samples.map((sample, index) => {
    let reach = Math.min(AVERAGE_SAMPLES, index, samples.length - 1 - index);
    let averaged = samples.slice(index - reach, index + reach + 1);
    let mean = (axis: 0 | 1) =>
      averaged.reduce((sum, { coordinates }) => sum + coordinates[axis], 0) / averaged.length;
    return { ...sample, coordinates: [mean(0), mean(1)] };
  });
}

/** Returns the lines between the points. The progress goes from `startProgress` to 1. */
export function routeLines(points: RoutePoint[], startProgress: number): RouteLines {
  let places = points.map(({ coordinates }) => MercatorCoordinate.fromLngLat(coordinates));
  let total = 0;
  let lengths = places.map(({ x, y }, index) => {
    let previous = places[index - 1];
    if (previous) total += Math.hypot(x - previous.x, y - previous.y);
    return total;
  });

  let features: RouteLines['features'] = [];
  for (let [index, { coordinates, inGap }] of points.entries()) {
    let previous = points[index - 1];
    if (!previous) continue;
    let share = total > 0 ? lengths[index]! / total : 1;
    let progress = startProgress + (1 - startProgress) * share;
    let properties = {
      progress: Math.round(progress * PROGRESS_STEPS) / PROGRESS_STEPS,
      inGap: inGap || previous.inGap,
    };
    let line = features.at(-1);
    if (
      line?.properties.progress === properties.progress &&
      line.properties.inGap === properties.inGap
    ) {
      line.geometry.coordinates.push(coordinates);
    } else {
      let geometry = {
        type: 'LineString' as const,
        coordinates: [previous.coordinates, coordinates],
      };
      features.push({ type: 'Feature', properties, geometry });
    }
  }
  return { type: 'FeatureCollection', features };
}

/** The size of a map area in CSS pixels. */
export type MapArea = { width: number; height: number };
/** A point of a route with its place in a map area, in CSS pixels from the top left corner. */
export type FittedPoint = RoutePoint & { x: number; y: number };
/** A route in the middle of a map area that shows all of it. */
export type FittedRoute = {
  points: FittedPoint[];
  zoom: number;
  area: MapArea;
};

/** Fits the whole route into a map area. North is at the top. */
export function fitRoute(route: RoutePoint[], area: MapArea): FittedRoute {
  let { width, height } = area;
  let places = route.map(({ coordinates }) => MercatorCoordinate.fromLngLat(coordinates));
  let [xs, ys] = [places.map(({ x }) => x), places.map(({ y }) => y)];
  let [left, right, top, bottom] = [
    Math.min(...xs),
    Math.max(...xs),
    Math.min(...ys),
    Math.max(...ys),
  ];
  let worldPixels = Math.min(
    width / (right - left),
    height / (bottom - top),
    512 * 2 ** MAX_FIT_ZOOM,
  );
  let points = route.map((point, index) => {
    let x = width / 2 + (xs[index]! - (left + right) / 2) * worldPixels;
    let y = height / 2 + (ys[index]! - (top + bottom) / 2) * worldPixels;
    return { ...point, x, y };
  });
  return { points, zoom: Math.log2(worldPixels / 512), area };
}
