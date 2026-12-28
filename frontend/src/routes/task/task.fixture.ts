import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { OtherTask } from '#lib/protocol/generated/OtherTask.js';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { NavigationStore } from '#lib/stores/navigation.svelte.js';
import { TaskEditor } from '#lib/stores/task-editor.svelte.js';
import { publishedTaskFixture } from '#lib/task/task.fixture.js';
import { RACING_RULES, RACING_ZONES } from '#lib/task/zones.fixture.js';
import { WAYPOINT_KIND } from '#lib/waypoints.js';

export const AACHEN = taskPoint('Aachen Merzbrück', 50.823, 6.186);
export const MARBURG = taskPoint('Marburg Schönstadt', 50.878, 8.817);
export const PADERBORN = taskPoint('Paderborn Haxterberg', 51.688, 8.774);
/** A free point 17 km north-west of `MARBURG`. */
export const FREE_POINT = {
  type: 'mapPosition',
  latitudeDegrees: 51,
  longitudeDegrees: 8.67,
} as const;

function taskPoint(name: string, latitudeDegrees: number, longitudeDegrees: number) {
  return {
    type: 'waypoint',
    name,
    latitudeDegrees,
    longitudeDegrees,
    elevationMeters: 190,
  } as const;
}

/** Returns a waypoint of a file with the name and the position of a target. */
export function waypointFeature({
  name,
  latitudeDegrees,
  longitudeDegrees,
}: Pick<
  NavigationTarget & { type: 'waypoint' },
  'name' | 'latitudeDegrees' | 'longitudeDegrees'
>): WaypointFeature {
  let kind = WAYPOINT_KIND.GLIDING_AIRFIELD;
  let rest = { sourceName: 'local.cup', kind, elevationMeters: 190, frequency: '', notes: '' };
  return {
    type: 'Feature',
    geometry: { type: 'Point', coordinates: [longitudeDegrees, latitudeDegrees] },
    properties: { id: name, name, ...rest },
  };
}

/**
 * Returns the task properties of `TaskSheet` for a task with these points. Its IDs count from 0. The
 * glider started and flies to the second point.
 */
export function taskFixture(
  targets: TaskPoint['target'][],
  task: Partial<PublishedTask> = {},
): { task: PublishedTask; taskEditor: TaskEditor } {
  let points = targets.map((target, id) => ({ id, target }));
  let start = { unixMilliseconds: Date.UTC(2026, 5, 20, 10, 15) };
  let navigation = new NavigationStore();
  navigation.task = publishedTaskFixture({
    points,
    nextId: points.length,
    target: points[1]?.id ?? null,
    progress: { reached: points.map((_, index) => (index === 0 ? start : null)) },
    ...task,
  });
  let accept = async () => true;
  let client = {
    changeTask: accept,
    openTask: accept,
    openNewTask: accept,
    copyTask: accept,
    copyTaskAtTakeoff: accept,
    removeTask: accept,
    undoTaskRemoval: accept,
    renameTask: accept,
  };
  let taskEditor = new TaskEditor(client, navigation);
  return { task: navigation.task, taskEditor };
}

/** Returns a racing task with these points that is not open, with some other values. */
export function otherTaskFixture(
  targets: TaskPoint['target'][],
  values: Partial<OtherTask> & { id: string },
): OtherTask {
  let points = targets.map((target, id) => ({ id, target }));
  let nextId = points.length;
  return { points, nextId, rules: RACING_RULES, zones: RACING_ZONES, ...values };
}
