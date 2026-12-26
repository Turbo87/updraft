import type { FeatureCollection, LineString, Polygon, Position } from 'geojson';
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
 * Returns the outline of the zone of each task point. `zones` are those of the rule set. The property
 * `selected` tells whether the point has the ID `selectedId`.
 *
 * Without a direction, a line has no feature, and another zone has only its full circles.
 */
export function zoneFeatures(
  points: TaskPoint[],
  zones: RuleSetZones,
  selectedId: number | null,
): FeatureCollection<LineString | Polygon, { selected: boolean }> {
  let features = routeCoordinates(points).flatMap((center, index) => {
    let zone = zoneOf(points[index], index, points.length, zones);
    let geometry = zoneOutline(zone, center, zoneAxis(points, index, zone));
    let properties = { selected: points[index].id === selectedId };
    return geometry ? [{ type: 'Feature' as const, geometry, properties }] : [];
  });
  return { type: 'FeatureCollection', features };
}

function zoneOutline(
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
  if (axis === null) {
    let radius = a1 === 180 ? r1 : a2 === 180 ? r2 : null;
    return radius ? polygon(circle(radius)) : null;
  }

  /** Returns an arc between two angles from the axis. */
  let edge = (radius: number, from: number, to: number) =>
    arc(center, radius, axis + from, axis + to);
  if (r1 === null) {
    // The map cannot show a sector without an outer limit yet, so it shows only the part inside R2.
    if (r2 === 0 || a2 === 0) return null;
    return polygon(a2 === 180 ? circle(r2) : [center, ...edge(r2, -a2, a2)]);
  }
  if (a1 === 180) {
    if (r2 === 0 || a2 === 180) return polygon(circle(r1));
    let hole = a2 === 0 ? circle(r2) : [center, ...edge(r2, a2, 360 - a2)];
    return polygon(circle(r1), hole);
  }
  let outer = edge(r1, -a1, a1);
  if (r2 === 0) return polygon([...outer, center]);
  if (a2 === 180) return polygon([...outer, ...edge(r2, a1, 360 - a1)]);
  if (a2 === 0) return polygon([...outer, ...edge(r2, a1, -a1)]);
  return polygon([...outer, ...edge(r2, a1, a2), center, ...edge(r2, -a2, -a1)]);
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
function destination([longitude, latitude]: Position, meters: number, bearing: number): Position {
  let output = Geodesic.STANDARD | Geodesic.LONG_UNROLL;
  let result = Geodesic.WGS84.Direct(latitude, longitude, bearing, meters, output);
  return [result.lon2!, result.lat2!];
}
