import type { FeatureCollection, MultiLineString, Point, Position } from 'geojson';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';

import { isArea } from '#lib/task/areas.js';
import { zoneOf } from '#lib/task/zones.js';
import { equalDistanceLine } from './equal-distance';
import { placeCoordinates, routeCoordinates } from './task-route';
import { zoneAxis } from './task-zones';

/** The route in flight of an AAT with the task that it belongs to. */
export type RouteInFlight = {
  task: PublishedTask;
  /** The longitude and the latitude of one place for each task point, in degrees. */
  places: Position[];
  /** The index of the next point, or the number of points after the finish. */
  nextIndex: number;
  /** The IDs of the points whose place is a manual target. */
  manualTargets: number[];
};

/** Tells how the map draws the mark of a target. */
type TargetMark = {
  /** Whether Updraft guides to the target. */
  next: boolean;
  manual: boolean;
  /** Whether the details of its area are open. */
  selected: boolean;
};

/**
 * Returns the route in flight of the open task, or `null` for a racing task.
 *
 * It is also `null` when the numbers of places and of points differ. After an edit, the new values arrive before the
 * new task.
 */
export function routeInFlight(
  task: PublishedTask,
  { route, manualTargets }: Pick<TaskValues, 'route' | 'manualTargets'>,
): RouteInFlight | null {
  let { points, target } = task;
  if (route.length === 0 || route.length !== points.length) return null;
  let next = points.findIndex(({ id }) => id === target);
  return {
    task,
    places: placeCoordinates(route),
    nextIndex: next < 0 ? points.length : next,
    manualTargets,
  };
}

/**
 * Returns the targets of the areas that get a mark, from the next area on. `selectedId` is the ID of the area with the
 * open details. An automatic target of another area has no mark while Updraft guides to it, because the marker of the
 * navigation target is there.
 */
export function targetMarks(
  { task, places, nextIndex, manualTargets }: RouteInFlight,
  guidesToTask: boolean,
  selectedId: number | null = null,
): FeatureCollection<Point, TargetMark> {
  let features = places.slice(0, -1).flatMap((coordinates, index) => {
    if (index < Math.max(1, nextIndex)) return [];
    let next = guidesToTask && index === nextIndex;
    let { id } = task.points[index];
    let manual = manualTargets.includes(id);
    let selected = id === selectedId;
    if (next && !manual && !selected) return [];
    let geometry = { type: 'Point' as const, coordinates };
    return [{ type: 'Feature' as const, geometry, properties: { next, manual, selected } }];
  });
  return { type: 'FeatureCollection', features };
}

/**
 * Returns the lines of equal distance through the places of the route, see `equalDistanceLine()`. A skipped area has no
 * line.
 */
export function equalDistanceLines({ task, places, nextIndex }: RouteInFlight): MultiLineString {
  let { points, zones, progress } = task;
  let centers = routeCoordinates(points);
  let lines = centers.flatMap((center, index) => {
    let isSkipped = index < nextIndex && !progress.reached[index];
    if (!isArea(task, index) || isSkipped) return [];
    let zone = zoneOf(points[index], index, points.length, zones);
    let [before, place, after] = places.slice(index - 1);
    return equalDistanceLine(zone, zoneAxis(points, index, zone), center, [before, place, after]);
  });
  return { type: 'MultiLineString', coordinates: lines };
}
