import type { Feature, FeatureCollection, LineString, Point, Position } from 'geojson';
import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { distance as turfDistance } from '@turf/distance';
import { MercatorCoordinate } from 'maplibre-gl';

import { circleRing, closestLongitude } from '#lib/geographic-position.js';
import { getLocale } from '#lib/paraglide/runtime.js';
import { convertDistance } from '#lib/units.js';
import { positionCoordinates } from './ownship';
import { pixelsPerMeter } from './trail';

/** The radii of the circles in the selected distance unit. */
const DISTANCES = [0.5, 1, 2, 5, 10, 20, 50, 100, 200, 500];

/** Smaller circles would crowd the ownship symbol. The radius is in CSS pixels. */
const MIN_RADIUS_PIXELS = 60;

/** Enough points that the largest circle on a screen looks round. */
const RING_POINTS = 180;

/** The camera of a map. A position has its longitude and its latitude in degrees. */
export type MapView = {
  zoom: number;
  /** The true direction that is at the top of the screen. */
  bearingDegrees: number;
  /** The corners of the map, clockwise from the top left corner. */
  corners: [number, number][];
  /** The corners of the area in which the center of a label can be, in the order of `corners`. */
  labelArea: [number, number][];
  /** Areas in which the center of a label cannot be, each with its corners in the order of `corners`. */
  covered: [number, number][][];
};

export type DistanceCircle = {
  /** The radius in the selected distance unit. */
  distance: number;
  /** The center of the label, or `null` when no part of the circle has space for it. */
  label: Position | null;
};

/**
 * Returns the distance circles that a map shows around the ownship, from the smallest to the largest.
 *
 * The label is at the top of the circle on the screen, or at the nearest point of the circle that is in
 * the `labelArea` and not `covered`.
 */
export function distanceCircles(
  position: LatLon,
  unit: DistanceUnit,
  { zoom, bearingDegrees, corners, labelArea, covered }: MapView,
): DistanceCircle[] {
  let longitude = closestLongitude(position.longitudeDegrees, corners[0][0]);
  let center = [longitude, position.latitudeDegrees];
  let minRadius = MIN_RADIUS_PIXELS / pixelsPerMeter(position.latitudeDegrees, zoom);
  let toCorners = corners.map((corner) => turfDistance(center, corner, { units: 'meters' }));
  let maxRadius = Math.max(...toCorners);
  let area = labelArea.map(toMercator);
  let coveredAreas = covered.map((area) => area.map(toMercator));

  return DISTANCES.flatMap((distance) => {
    let radius = radiusMeters(distance, unit);
    if (radius < minRadius || radius > maxRadius) return [];
    let ring = circleRing(center, radius, RING_POINTS, bearingDegrees);
    return [{ distance, label: labelPosition(ring, area, coveredAreas) }];
  });
}

/** Returns the lines of the circles at some distances around the ownship. */
export function circleLines(
  position: LatLon,
  unit: DistanceUnit,
  distances: number[],
): FeatureCollection<LineString> {
  let center = positionCoordinates(position);
  let features = distances.map((distance): Feature<LineString> => {
    let coordinates = circleRing(center, radiusMeters(distance, unit), RING_POINTS);
    let geometry = { type: 'LineString' as const, coordinates };
    return { type: 'Feature', properties: { distance }, geometry };
  });
  return { type: 'FeatureCollection', features };
}

/** Returns the centers of the labels. The property `text` has the distance and the unit. */
export function circleLabels(
  circles: DistanceCircle[],
  unit: DistanceUnit,
): FeatureCollection<Point> {
  let features = circles.flatMap(({ distance, label }): Feature<Point>[] => {
    if (!label) return [];
    let text = `${distance.toLocaleString(getLocale())} ${unit}`;
    let geometry = { type: 'Point' as const, coordinates: label };
    return [{ type: 'Feature', properties: { text }, geometry }];
  });
  return { type: 'FeatureCollection', features };
}

function radiusMeters(distance: number, unit: DistanceUnit): number {
  return distance / convertDistance(1, unit);
}

/**
 * Follows a ring from its first point in both directions to the nearest point that is in an area and in
 * none of the covered areas. All areas are convex.
 */
function labelPosition(
  ring: Position[],
  area: MercatorCoordinate[],
  covered: MercatorCoordinate[][],
): Position | null {
  let points = ring.map(toMercator);
  let last = points.length - 1;
  for (let index = 0; index < last / 2; index++) {
    // Of two points at the same distance, the left one is farther from the Main Menu control.
    let point =
      firstFreePoint(points[last - index], points[last - index - 1], area, covered) ??
      firstFreePoint(points[index], points[index + 1], area, covered);
    if (point) return point.toLngLat().toArray();
  }
  return null;
}

/** Returns the first point of a line that is in an area and in none of the covered areas. */
function firstFreePoint(
  from: MercatorCoordinate,
  to: MercatorCoordinate,
  area: MercatorCoordinate[],
  covered: MercatorCoordinate[][],
): MercatorCoordinate | null {
  let inside = partInside(from, to, area);
  if (!inside) return null;
  let [start, end] = inside;
  let coveredParts = covered
    .map((area) => partInside(from, to, area))
    .filter((part) => part !== null)
    .sort(([enterA], [enterB]) => enterA - enterB);
  for (let [enter, leave] of coveredParts) if (enter <= start) start = Math.max(start, leave);
  if (start >= end) return null;
  let between = (from: number, to: number) => from + (to - from) * start;
  return new MercatorCoordinate(between(from.x, to.x), between(from.y, to.y));
}

/**
 * Returns the parts of a line at which it enters and leaves a convex area, from 0 to 1. The corners of
 * the area are clockwise.
 */
function partInside(
  from: MercatorCoordinate,
  to: MercatorCoordinate,
  area: MercatorCoordinate[],
): [number, number] | null {
  let [enter, leave] = [0, 1];
  for (let [index, start] of area.entries()) {
    let end = area[(index + 1) % area.length];
    // Positive on the inner side of this edge of the area.
    let side = ({ x, y }: MercatorCoordinate) =>
      (end.x - start.x) * (y - start.y) - (end.y - start.y) * (x - start.x);
    let [fromSide, toSide] = [side(from), side(to)];
    if (fromSide < 0 && toSide < 0) return null;
    let crossing = fromSide / (fromSide - toSide);
    if (fromSide < 0) enter = Math.max(enter, crossing);
    if (toSide < 0) leave = Math.min(leave, crossing);
  }
  return enter <= leave ? [enter, leave] : null;
}

function toMercator([longitude, latitude]: Position): MercatorCoordinate {
  return MercatorCoordinate.fromLngLat([longitude, latitude]);
}
