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
 * other points of the task are at the same place.
 *
 * The direction is opposite to the middle between the two legs, as in the German contest rules. It is
 * opposite to the only leg of the start and of the finish. Legs in a straight line have no middle, and
 * the zone then opens to the left of the course. A neighbor at the same place gives no direction, so
 * the next point behind it counts.
 */
export function zoneAxis(points: TaskPoint[], index: number): number | null {
  let route = routeCoordinates(points);
  let isElsewhere = ({ target }: TaskPoint) => !areAtSamePlace(target, points[index].target);
  let previous = points.findLastIndex((point, other) => other < index && isElsewhere(point));
  let next = points.findIndex((point, other) => other > index && isElsewhere(point));
  let neighbors = [previous, next].filter((other) => other >= 0);
  if (neighbors.length === 0) return null;
  let [from, to = from] = neighbors.map(
    (other) => legBetween(route[index], route[other]).bearingDegrees,
  );
  // From -180° up to 180° without 180°, so that a straight line always gives the same side.
  let turn = ((to - from + 540) % 360) - 180;
  return from + turn / 2 + 180;
}

/**
 * Returns the outline of the zone of each task point, with the zones of the rule set. The property
 * `selected` tells whether the point has the ID `selectedId`.
 *
 * A zone without a direction is not complete: a line has no feature, and a sector has only its
 * cylinder.
 */
export function zoneFeatures(
  points: TaskPoint[],
  zones: RuleSetZones,
  selectedId: number | null,
): FeatureCollection<LineString | Polygon, { selected: boolean }> {
  let features = routeCoordinates(points).flatMap((center, index) => {
    let zone = zoneOf(zones, index, points.length);
    let geometry = zoneOutline(zone, center, zoneAxis(points, index));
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
  if (zone.type === 'cylinder') return polygon(arc(center, zone.radiusMeters, 0, 360));
  if (zone.type === 'line') {
    if (axis === null) return null;
    let half = zone.lengthMeters / 2;
    let [left, right] = [axis - 90, axis + 90].map((bearing) => destination(center, half, bearing));
    // On the map, a straight line between the ends would miss the point by some meters.
    return { type: 'LineString', coordinates: [left, center, right] };
  }
  let { radiusMeters, innerRadiusMeters } = zone;
  // The map cannot show a sector without an outer limit yet.
  if (axis === null || radiusMeters === null) {
    return polygon(arc(center, innerRadiusMeters, 0, 360));
  }
  let half = zone.angleDegrees / 2;
  return polygon([
    ...arc(center, innerRadiusMeters, axis + half, axis + 360 - half),
    ...arc(center, radiusMeters, axis - half, axis + half),
  ]);
}

function polygon(ring: Position[]): Polygon {
  return { type: 'Polygon', coordinates: [[...ring, ring[0]]] };
}

/** Returns the positions of an arc around a center, clockwise between two true bearings in degrees. */
function arc(center: Position, radiusMeters: number, from: number, to: number): Position[] {
  let steps = Math.ceil((to - from) / ARC_STEP);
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
