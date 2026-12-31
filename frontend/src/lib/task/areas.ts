import type { Position } from 'geojson';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';

import { routeCoordinates } from '#lib/map/task-route.js';
import { zoneAxis, zoneOutline, zoneReach } from '#lib/map/task-zones.js';
import { legBetween } from './legs.js';
import { isInZone, zoneOf } from './zones.js';

/** The parts of a task that its areas depend on. */
type AreaTask = Pick<PublishedTask, 'points' | 'rules' | 'zones'>;

/** Tells whether the point with this index is an area of an AAT. */
export function isArea({ points, rules }: Pick<AreaTask, 'points' | 'rules'>, index: number) {
  return rules.ruleSet === 'aat' && index > 0 && index < points.length - 1;
}

/** Returns the index of the area whose point has this ID, or `null` when the task has no such area. */
export function areaIndex(task: AreaTask, id: string): number | null {
  let index = task.points.findIndex((point) => String(point.id) === id);
  return isArea(task, index) ? index : null;
}

/** Returns the indexes of the areas that contain a position. A racing task has no areas. */
export function areasAt(task: AreaTask, position: LatLon): number[] {
  let indexes = [...task.points.keys()];
  return indexes.filter((index) => isArea(task, index) && isInArea(task, index, position));
}

/** Tells whether the area with this index contains a position. */
export function isInArea(
  { points, zones }: AreaTask,
  index: number,
  { latitudeDegrees, longitudeDegrees }: LatLon,
): boolean {
  let zone = zoneOf(points[index], index, points.length, zones);
  let leg = legBetween(routeCoordinates(points)[index], [longitudeDegrees, latitudeDegrees]);
  return isInZone(zone, zoneAxis(points, index, zone), leg);
}

/**
 * Returns the closed edges of the area with this index: its outline, and for a ring also the edge of the hole. An area
 * without an outer limit ends at its `zoneReach()`.
 */
export function areaEdges({ points, zones }: AreaTask, index: number): Position[][] {
  let zone = zoneOf(points[index], index, points.length, zones);
  let limited = { ...zone, r1Meters: zoneReach(zone) };
  let center = routeCoordinates(points)[index];
  let outline = zoneOutline(limited, center, zoneAxis(points, index, zone));
  return outline?.type === 'Polygon' ? outline.coordinates : [];
}
