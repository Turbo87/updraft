import type { Position } from 'geojson';
import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { distance as turfDistance } from '@turf/distance';
import { MercatorCoordinate } from 'maplibre-gl';

import { circleRing } from '#lib/geographic-position.js';
import { convertDistance } from '#lib/units.js';
import { positionCoordinates } from './ownship';
import { pixelsPerMeter } from './trail';

/** The radii of the circles in the selected distance unit. */
const DISTANCES = [0.5, 1, 2, 5, 10, 20, 50, 100, 200, 500];

/** Smaller circles would crowd the ownship symbol. The radius is in CSS pixels. */
const MIN_RADIUS_PIXELS = 60;

/** Enough points that the largest circle on a screen looks round. */
export const RING_POINTS = 180;

/** A place on the screen in CSS pixels, from the top left corner of the map. */
export type ScreenPoint = {
  x: number;
  y: number;
  /** The size of a label at this place. It is less than 1 in the distant part of a tilted map. */
  scale: number;
};

/** The sides of an area on the screen in CSS pixels, from the top left corner of the map. */
export type ScreenArea = { left: number; top: number; right: number; bottom: number };

/** The places on the screen in which the center of a label can be. */
export type LabelSpace = {
  area: ScreenArea;
  /** Parts of the area in which the center of a label cannot be. */
  covered: ScreenArea[];
};

/**
 * Returns the radii of the circles that a map shows around the ownship, in the distance unit and from
 * the smallest to the largest.
 *
 * `corners` are the longitude and the latitude of each corner of the map.
 */
export function visibleDistances(
  position: LatLon,
  unit: DistanceUnit,
  zoom: number,
  corners: Position[],
): number[] {
  let center = positionCoordinates(position);
  let minRadius = MIN_RADIUS_PIXELS / pixelsPerMeter(position.latitudeDegrees, zoom);
  let toCorners = corners.map((corner) => turfDistance(center, corner, { units: 'meters' }));
  let maxRadius = Math.max(...toCorners);
  return DISTANCES.filter((distance) => {
    let radius = radiusMeters(distance, unit);
    return radius >= minRadius && radius <= maxRadius;
  });
}

/**
 * Returns the points of a circle relative to its center, as pairs of `x` and `y` in units of
 * `MercatorCoordinate`.
 *
 * The first point is in the direction of `bearingDegrees`, which is a true bearing. The other points
 * follow clockwise, and the last point is the first one again.
 */
export function circleOffsets(
  latitudeDegrees: number,
  distance: number,
  unit: DistanceUnit,
  bearingDegrees: number,
): Float32Array {
  let center = MercatorCoordinate.fromLngLat([0, latitudeDegrees]);
  let radius = radiusMeters(distance, unit);
  let ring = circleRing([0, latitudeDegrees], radius, RING_POINTS, bearingDegrees);
  let offsets = ring.flatMap(([longitude, latitude]) => {
    let { x, y } = MercatorCoordinate.fromLngLat([longitude, latitude]);
    return [x - center.x, y - center.y];
  });
  return new Float32Array(offsets);
}

function radiusMeters(distance: number, unit: DistanceUnit): number {
  return distance / convertDistance(1, unit);
}

/**
 * Returns the center of the label of a circle, or `null` when no part of the circle has space for it.
 *
 * The label is at the first point of the circle, or at the nearest point of the circle in both
 * directions that has space. `pointAt` returns a point of `circleOffsets()` on the screen, or `null`
 * for a point behind the camera.
 */
export function labelPosition(
  pointAt: (index: number) => ScreenPoint | null,
  space: LabelSpace,
): ScreenPoint | null {
  let left = pointAt(RING_POINTS);
  let right = pointAt(0);
  for (let index = 1; index <= RING_POINTS / 2; index++) {
    let nextLeft = pointAt(RING_POINTS - index);
    let nextRight = pointAt(index);
    // Of two points at the same distance, the left one is farther from the Main Menu control.
    let point = firstFreePoint(left, nextLeft, space) ?? firstFreePoint(right, nextRight, space);
    if (point) return point;
    left = nextLeft;
    right = nextRight;
  }
  return null;
}

/** Returns the first point of a line that has space for the center of a label. */
function firstFreePoint(
  from: ScreenPoint | null,
  to: ScreenPoint | null,
  { area, covered }: LabelSpace,
): ScreenPoint | null {
  if (!from || !to) return null;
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
  return {
    x: between(from.x, to.x),
    y: between(from.y, to.y),
    scale: between(from.scale, to.scale),
  };
}

/** Returns the parts of a line at which it enters and leaves an area, from 0 to 1. */
function partInside(
  from: ScreenPoint,
  to: ScreenPoint,
  { left, top, right, bottom }: ScreenArea,
): [number, number] | null {
  let [enter, leave] = [0, 1];
  // The distances of both ends from each side of the area, positive on the inner side.
  let distances = [
    [from.x - left, to.x - left],
    [from.y - top, to.y - top],
    [right - from.x, right - to.x],
    [bottom - from.y, bottom - to.y],
  ];
  for (let [fromSide, toSide] of distances) {
    if (fromSide < 0 && toSide < 0) return null;
    let crossing = fromSide / (fromSide - toSide);
    if (fromSide < 0) enter = Math.max(enter, crossing);
    if (toSide < 0) leave = Math.min(leave, crossing);
  }
  return enter <= leave ? [enter, leave] : null;
}
