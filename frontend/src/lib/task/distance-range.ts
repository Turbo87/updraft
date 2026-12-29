import type { Position } from 'geojson';
import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { RuleSet } from '#lib/protocol/generated/RuleSet.js';
import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';

import { routeCoordinates } from '#lib/map/task-route.js';
import { zoneAxis, zoneOutline } from '#lib/map/task-zones.js';
import { formatDistance } from '#lib/units.js';
import { legBetween, shorten, taskLegs, totalDistance } from './legs.js';
import { finishReduction, zoneOf } from './zones.js';

const EARTH_RADIUS = 6_371_000;

/**
 * The largest distance between two places at the edge of an area, as a part of its outer radius. It is
 * just above the distance between two positions of an arc from `zoneOutline()`, so that an outer arc
 * gets no more places.
 *
 * With a radius of 20 km, the range can thus differ from the exact one by about 20 m. The shortest route
 * can differ by up to 1 km when areas overlap, which the contest rules do not allow.
 */
const EDGE_STEP = 1 / 19;

/** The lengths of the shortest and of the longest route through the areas of an AAT. */
export type DistanceRange = {
  shortestMeters: number;
  longestMeters: number;
};

/** The coordinates of a place in meters from the center of the WGS84 ellipsoid. */
type Vector = [x: number, y: number, z: number];

/** A place where routes from the start end, with the range of their lengths. */
type RouteEnd = DistanceRange & { position: Position; vector: Vector };

type Area = {
  edge: Position[];
  contains: (position: Position) => boolean;
};

/**
 * Finds the range of the distance of an AAT. Each route goes from the center of the start through one
 * place of each area to the finish. It ends at the same place as the last leg of `taskLegs()`.
 *
 * The longest route turns at the edges of the areas. The shortest route also turns at an edge or
 * crosses it, unless it is already inside of an area at its last place. This place then counts for both
 * areas. No other places inside of an area can make a route longer or shorter.
 *
 * An area without an outer limit counts only with its center.
 */
export function distanceRange(points: TaskPoint[], zones: RuleSetZones): DistanceRange {
  let route = routeCoordinates(points);
  if (route.length < 2) return { shortestMeters: 0, longestMeters: 0 };

  let start = { position: route[0], vector: toVector(route[0]) };
  let ends: RouteEnd[] = [{ ...start, shortestMeters: 0, longestMeters: 0 }];
  for (let index = 1; index < route.length - 1; index++) {
    let area = findArea(points, index, route[index], zones);
    let lastPlaces = ends.map(({ position }) => position);
    let places = area ? [...area.edge, ...lastPlaces.filter(area.contains)] : [route[index]];
    ends = places.map((place) => extendRoutes(ends, place));
  }
  let reduction = finishReduction(points, zones);
  let { shortestMeters, longestMeters } = extendRoutes(ends, route.at(-1)!, reduction);
  return { shortestMeters, longestMeters };
}

/**
 * Returns the total distance of a racing task, such as `480 km`, or the range of an AAT, such as
 * `331–411 km`. When both ends of a range have the same text, it returns only one of them.
 */
export function distanceText(
  points: TaskPoint[],
  ruleSet: RuleSet,
  zones: RuleSetZones,
  unit: DistanceUnit,
): string {
  let ends = [totalDistance(taskLegs(points, zones))];
  if (ruleSet === 'aat') {
    let { shortestMeters, longestMeters } = distanceRange(points, zones);
    ends = [shortestMeters, longestMeters];
  }
  let texts = new Set(ends.map((meters) => formatDistance(meters, unit)));
  return `${[...texts].join('–')}\u00a0${unit}`;
}

/**
 * Extends the shortest and the longest of all routes to another place. At the finish, `reduction` is its
 * `finishReduction()`.
 */
function extendRoutes(ends: RouteEnd[], position: Position, reduction = 0): RouteEnd {
  let vector = toVector(position);
  let shortestMeters = Infinity;
  let longestMeters = 0;
  for (let end of ends) {
    let distance = shorten(distanceBetween(end.vector, vector), reduction);
    shortestMeters = Math.min(shortestMeters, end.shortestMeters + distance);
    longestMeters = Math.max(longestMeters, end.longestMeters + distance);
  }
  return { position, vector, shortestMeters, longestMeters };
}

/** Returns the area of the turnpoint with this index, or `null` when only its center counts. */
function findArea(
  points: TaskPoint[],
  index: number,
  center: Position,
  zones: RuleSetZones,
): Area | null {
  let zone = zoneOf(points[index], index, points.length, zones);
  if (zone.r1Meters === null) return null;
  let axis = zoneAxis(points, index, zone);
  let outline = zoneOutline(zone, center, axis);
  // Without a direction, a sector has only the edge of its inner cylinder, or none.
  if (outline?.type !== 'Polygon') return null;

  let step = EDGE_STEP * zone.r1Meters;
  let edge = outline.coordinates.flatMap((ring) =>
    ring.slice(1).flatMap((to, index) => placesBetween(ring[index], to, step)),
  );
  return { edge, contains: (position) => isInZone(zone, axis ?? 0, center, position) };
}

/** Returns the places on a straight line at most `stepMeters` apart, with its start but without its end. */
function placesBetween(from: Position, to: Position, stepMeters: number): Position[] {
  let count = Math.ceil(distanceBetween(toVector(from), toVector(to)) / stepMeters);
  return Array.from({ length: count }, (_, index) =>
    from.map((value, axis) => value + ((to[axis] - value) * index) / count),
  );
}

/** Tells whether a zone that is not a line contains a position. */
function isInZone(zone: Zone, axis: number, center: Position, position: Position): boolean {
  let { distanceMeters, bearingDegrees } = legBetween(center, position);
  let angle = Math.abs(((bearingDegrees - axis + 900) % 360) - 180);
  // With an angle of 0°, no place inside of R2 belongs to the zone, not even its center.
  let hasInnerSector = zone.a2Degrees > 0;
  if (hasInnerSector && distanceMeters <= zone.r2Meters && angle <= zone.a2Degrees) return true;
  let isInRing = distanceMeters >= zone.r2Meters && distanceMeters <= (zone.r1Meters ?? Infinity);
  return isInRing && angle <= zone.a1Degrees;
}

/** Returns the vector of a longitude and a latitude on the WGS84 ellipsoid. */
function toVector([longitude, latitude]: Position): Vector {
  let [lambda, phi] = [longitude, latitude].map((degrees) => (degrees * Math.PI) / 180);
  let equatorRadius = 6_378_137;
  let eccentricitySquared = 0.00669437999014;
  let normal = equatorRadius / Math.sqrt(1 - eccentricitySquared * Math.sin(phi) ** 2);
  return [
    normal * Math.cos(phi) * Math.cos(lambda),
    normal * Math.cos(phi) * Math.sin(lambda),
    normal * (1 - eccentricitySquared) * Math.sin(phi),
  ];
}

/**
 * Returns the distance between two places on the WGS84 ellipsoid in meters. The range needs thousands
 * of distances for each move of a dragged point, and `legBetween()` is too slow for this.
 *
 * It calculates the arc from the straight line through the earth. The error is less than 2 m up to
 * 500 km, and less than 20 m up to 1000 km.
 */
function distanceBetween(a: Vector, b: Vector): number {
  let squared = (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2;
  return Math.sqrt(squared) * (1 + squared / (24 * EARTH_RADIUS ** 2));
}
