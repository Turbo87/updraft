import type { MultiLineString, MultiPoint, Position } from 'geojson';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';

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
};

/**
 * Returns the route in flight of the open task, or `null` for a racing task.
 *
 * It is also `null` when the numbers of places and of points differ. After an edit, the new values arrive before the
 * new task.
 */
export function routeInFlight(
  task: PublishedTask,
  { route }: Pick<TaskValues, 'route'>,
): RouteInFlight | null {
  let { points, target } = task;
  if (route.length === 0 || route.length !== points.length) return null;
  let next = points.findIndex(({ id }) => id === target);
  return {
    task,
    places: placeCoordinates(route),
    nextIndex: next < 0 ? points.length : next,
  };
}

/**
 * Returns the targets of the areas that get a mark, from the next area on. The next target has no mark while Updraft
 * guides to it, because the marker of the navigation target is there.
 */
export function targetMarks(
  { places, nextIndex }: RouteInFlight,
  guidesToTask: boolean,
): MultiPoint {
  let first = Math.max(1, guidesToTask ? nextIndex + 1 : nextIndex);
  return { type: 'MultiPoint', coordinates: places.slice(first, -1) };
}

/**
 * Returns the lines of equal distance through the places of the route, see `equalDistanceLine()`. A skipped area has no
 * line.
 */
export function equalDistanceLines({ task, places, nextIndex }: RouteInFlight): MultiLineString {
  let { points, zones, progress } = task;
  let centers = routeCoordinates(points);
  let lines = centers.flatMap((center, index) => {
    let isArea = index > 0 && index < points.length - 1;
    let isSkipped = index < nextIndex && !progress.reached[index];
    if (!isArea || isSkipped) return [];
    let zone = zoneOf(points[index], index, points.length, zones);
    let [before, place, after] = places.slice(index - 1);
    return equalDistanceLine(zone, zoneAxis(points, index, zone), center, [before, place, after]);
  });
  return { type: 'MultiLineString', coordinates: lines };
}
