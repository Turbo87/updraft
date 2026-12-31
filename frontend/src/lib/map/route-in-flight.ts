import type { MultiPoint, Position } from 'geojson';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';

import { placeCoordinates } from './task-route';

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
