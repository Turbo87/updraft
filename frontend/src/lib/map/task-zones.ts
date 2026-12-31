import type {
  Feature,
  FeatureCollection,
  LineString,
  MultiLineString,
  Polygon,
  Position,
} from 'geojson';
import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';

import { Geodesic } from 'geographiclib-geodesic';

import { areAtSamePlace } from '#lib/navigation-target.js';
import { legBetween } from '#lib/task/legs.js';
import { zoneOf } from '#lib/task/zones.js';
import { routeCoordinates } from './task-route';

/** The largest angle between two positions of an arc in degrees. An arc of 10 km looks round at zoom 14. */
const ARC_STEP = 3;

/** The length over which a sector without an outer limit fades out, in meters from its inner radius. */
const FADE_LENGTH = 10_000;
/** The number of bands of a fade. With fewer bands, their edges are visible in the zone of a selected point. */
const FADE_BANDS = 24;

/** The points whose zones stand out on the map. */
type ZoneMarks = {
  /** The ID of the point with the open details, or `null` without such a point. */
  selectedId: number | null;
  /** The ID of the next point, or `null` when its zone does not stand out. */
  nextId: number | null;
};

/** A part of a zone on the map. */
type ZoneFeature = Feature<
  LineString | MultiLineString | Polygon,
  {
    /** Whether the zone belongs to the point with the open details. */
    selected: boolean;
    /** Whether the zone belongs to the next point. */
    next: boolean;
    /** Whether a polygon has a line at its edge. */
    outlined: boolean;
    /** The part of the normal opacity, from 0 to 1. */
    opacity: number;
  }
>;

/**
 * Returns the true direction in which the zone of a task point opens, in degrees, or `null` when the
 * other points of the task are at the same place. It is opposite to the center line of the zone.
 *
 * A symmetrical zone opens away from the middle between the two legs, or from the only leg of the
 * start and of the finish. Legs in a straight line have no middle, and the zone then opens to the left
 * of the course. A neighbor at the same place gives no direction, so the next point behind it counts.
 * A zone also uses the legs when its style names a point that does not exist or is at the same place.
 *
 * The direction of each leg is that at the point of the zone, as in the rules. SeeYou takes the
 * direction at the start of the leg, which can turn a zone by more than 1°.
 */
export function zoneAxis(
  points: TaskPoint[],
  index: number,
  { style, a12Degrees }: Pick<Zone, 'style' | 'a12Degrees'>,
): number | null {
  if (style === 'fixed') return a12Degrees + 180;
  let route = routeCoordinates(points);
  let isElsewhere = ({ target }: TaskPoint) => !areAtSamePlace(target, points[index].target);
  let bearingTo = (other: number) => legBetween(route[index], route[other]).bearingDegrees;
  let previous = points.findLastIndex((point, other) => other < index && isElsewhere(point));
  let next = points.findIndex((point, other) => other > index && isElsewhere(point));

  if (style === 'toNextPoint' && next >= 0) return bearingTo(next) + 180;
  if (style === 'toPreviousPoint' && previous >= 0) return bearingTo(previous) + 180;
  if (style === 'toStartPoint' && isElsewhere(points[0])) return bearingTo(0) + 180;

  let neighbors = [previous, next].filter((other) => other >= 0);
  if (neighbors.length === 0) return null;
  let [from, to = from] = neighbors.map(bearingTo);
  // From -180° up to 180° without 180°, so that a straight line always gives the same side.
  let turn = ((to - from + 540) % 360) - 180;
  return from + turn / 2 + 180;
}

/**
 * Returns the zone of each task point. `zones` are those of the rule set.
 *
 * Without a direction, a line has no feature, and another zone has only its full circles.
 */
export function zoneFeatures(
  points: TaskPoint[],
  zones: RuleSetZones,
  { selectedId, nextId }: ZoneMarks,
): FeatureCollection<ZoneFeature['geometry'], ZoneFeature['properties']> {
  let features = routeCoordinates(points).flatMap((center, index): ZoneFeature[] => {
    let zone = zoneOf(points[index], index, points.length, zones);
    let axis = zoneAxis(points, index, zone);
    let { id } = points[index];
    let marks = { selected: id === selectedId, next: id === nextId };
    if (zone.r1Meters === null && axis !== null) return fadingSector(zone, center, axis, marks);
    let geometry = zoneOutline(zone, center, axis);
    let properties = { ...marks, outlined: true, opacity: 1 };
    return geometry ? [{ type: 'Feature', geometry, properties }] : [];
  });
  return { type: 'FeatureCollection', features };
}

/**
 * Returns the distance from the point to the outer edge of its zone on the map, in meters. A sector
 * without an outer limit ends where its fade ends.
 */
export function zoneReach({ r1Meters, r2Meters }: Zone): number {
  return r1Meters ?? r2Meters + FADE_LENGTH;
}

/** Returns the shape of a zone. A sector without an outer limit has one only without an axis. */
export function zoneOutline(
  zone: Zone,
  center: Position,
  axis: number | null,
): LineString | Polygon | null {
  let { r1Meters: r1, a1Degrees: a1, r2Meters: r2, a2Degrees: a2 } = zone;
  let circle = (radius: number) => arc(center, radius, 0, 360);
  if (zone.line) {
    if (axis === null || r1 === null) return null;
    let [left, right] = [axis - 90, axis + 90].map((bearing) => destination(center, r1, bearing));
    // On the map, a straight line between the ends would miss the point by some meters.
    return { type: 'LineString', coordinates: [left, center, right] };
  }
  // A ring is the same in each direction.
  if (a1 === 180 && a2 === 0) axis ??= 0;
  if (axis === null || r1 === null) {
    let radius = a1 === 180 ? r1 : a2 === 180 ? r2 : null;
    return radius ? polygon(circle(radius)) : null;
  }
  if (a1 === 180) {
    if (r2 === 0 || a2 === 180) return polygon(circle(r1));
    let hole = a2 === 0 ? circle(r2) : [center, ...arc(center, r2, axis + a2, axis + 360 - a2)];
    return polygon(circle(r1), hole);
  }
  return polygon([...arc(center, r1, axis - a1, axis + a1), ...innerEdge(zone, center, axis)]);
}

/** Returns the part of the outline of a sector that is not its outer arc, from the right to the left side. */
function innerEdge(
  { a1Degrees: a1, r2Meters: r2, a2Degrees: a2 }: Zone,
  center: Position,
  axis: number,
): Position[] {
  if (r2 === 0) return [center];
  /** Returns an arc between two angles from the axis. */
  let edge = (from: number, to: number) => arc(center, r2, axis + from, axis + to);
  if (a2 === 180) return edge(a1, 360 - a1);
  if (a2 === 0) return edge(a1, -a1);
  return [...edge(a1, a2), center, ...edge(-a2, -a1)];
}

/**
 * Returns a sector without an outer limit as bands that fade out. It has no line at its outer edge,
 * because the end of the last band is not a limit of the zone.
 *
 * The bands do not overlap, because the opacity of overlapping fills adds up.
 */
function fadingSector(
  zone: Zone,
  center: Position,
  axis: number,
  marks: Pick<ZoneFeature['properties'], 'selected' | 'next'>,
): ZoneFeature[] {
  let { a1Degrees: a1, r2Meters: r2 } = zone;
  let inner = innerEdge(zone, center, axis);
  let arcs = Array.from({ length: FADE_BANDS + 1 }, (_, index) =>
    arc(center, r2 + (index * FADE_LENGTH) / FADE_BANDS, axis - a1, axis + a1),
  );
  let bands = arcs.slice(1).flatMap((far, index): ZoneFeature[] => {
    let near = arcs[index];
    let band = polygon([...far, ...(index === 0 ? inner : near.toReversed())]);
    let sides = [
      [near[0], far[0]],
      [near.at(-1)!, far.at(-1)!],
    ];
    let properties = { ...marks, outlined: false, opacity: 1 - index / FADE_BANDS };
    return [
      { type: 'Feature', geometry: band, properties },
      { type: 'Feature', geometry: { type: 'MultiLineString', coordinates: sides }, properties },
    ];
  });
  if (r2 === 0) return bands;
  let properties = { ...marks, outlined: false, opacity: 1 };
  let geometry = { type: 'LineString' as const, coordinates: inner };
  return [{ type: 'Feature', geometry, properties }, ...bands];
}

/** Closes each ring. The first one is the outline, and the others are holes. */
function polygon(...rings: Position[][]): Polygon {
  return { type: 'Polygon', coordinates: rings.map((ring) => [...ring, ring[0]]) };
}

/** Returns the positions of an arc around a center, from one true bearing to another in degrees. */
function arc(center: Position, radiusMeters: number, from: number, to: number): Position[] {
  let steps = Math.max(1, Math.ceil(Math.abs(to - from) / ARC_STEP));
  return Array.from({ length: steps + 1 }, (_, step) =>
    destination(center, radiusMeters, from + ((to - from) * step) / steps),
  );
}

/**
 * Returns the position at a distance and a true bearing from another one, on the WGS84 ellipsoid. Its
 * longitude is outside of ±180° when it is on the other side of the antimeridian.
 */
export function destination(
  [longitude, latitude]: Position,
  meters: number,
  bearing: number,
): Position {
  let output = Geodesic.STANDARD | Geodesic.LONG_UNROLL;
  let result = Geodesic.WGS84.Direct(latitude, longitude, bearing, meters, output);
  return [result.lon2!, result.lat2!];
}
