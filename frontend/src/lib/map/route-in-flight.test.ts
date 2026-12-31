import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
import type { RouteInFlight } from './route-in-flight';

import { expect, it } from 'vitest';

import { localTime, publishedTaskFixture, taskValuesFixture } from '#lib/task/task.fixture.js';
import { AAT_RULES, AAT_ZONES } from '#lib/task/zones.fixture.js';
import { equalDistanceLine } from './equal-distance';
import { equalDistanceLines, routeInFlight, targetMarks } from './route-in-flight';

const PLACES: LatLon[] = [179, -179.5, -179, 179.5, 179].map((longitudeDegrees, index) => ({
  latitudeDegrees: 50 + index / 10,
  longitudeDegrees,
}));

/** Returns an AAT with three areas. `target` is the ID of the next point. */
function aat(target: number | null, reachedCount = 0): PublishedTask {
  let points = PLACES.map(({ latitudeDegrees, longitudeDegrees }, id) => ({
    id: id + 10,
    target: { type: 'mapPosition' as const, latitudeDegrees, longitudeDegrees },
  }));
  let reached = points.map((_, index) => (index < reachedCount ? localTime(12, index) : null));
  return publishedTaskFixture({
    points,
    rules: AAT_RULES,
    zones: AAT_ZONES,
    target,
    progress: { reached },
  });
}

function values(route = PLACES) {
  return taskValuesFixture({ route });
}

/** Returns the mark of the target in the area with this index. */
function mark(
  { places }: RouteInFlight,
  index: number,
  marks: { next?: boolean; manual?: boolean; selected?: boolean } = {},
) {
  let geometry = { type: 'Point', coordinates: places[index] };
  let properties = { next: false, manual: false, selected: false, ...marks };
  return { type: 'Feature', geometry, properties };
}

it('has one place for each point and the index of the next point', () => {
  let route = routeInFlight(aat(12), values());
  // The legs across the antimeridian stay short.
  expect(route?.places.map(([longitude]) => longitude)).toEqual([179, 180.5, 181, 179.5, 179]);
  expect(route?.nextIndex).toBe(2);
  expect(routeInFlight(aat(null, 5), values())?.nextIndex).toBe(5);
});

it('is missing in a racing task and while the values belong to another task', () => {
  expect(routeInFlight(aat(12), values([]))).toBeNull();
  expect(routeInFlight(aat(12), values(PLACES.slice(1)))).toBeNull();
  expect(routeInFlight(publishedTaskFixture(), values([]))).toBeNull();
});

it.each([
  { state: 'before the start', target: 10, marked: [1, 2, 3] },
  { state: 'on the task', target: 12, marked: [3] },
  { state: 'on the way to the finish', target: 14, marked: [] },
  { state: 'after the finish', target: null, marked: [] },
])('marks the targets after the next one $state', ({ target, marked }) => {
  let route = routeInFlight(aat(target, 5), values())!;
  let marks = marked.map((index) => mark(route, index));
  expect(targetMarks(route, true).features).toEqual(marks);
});

it('also marks the next target while the pilot flies to another place', () => {
  let route = routeInFlight(aat(12, 2), values())!;
  expect(targetMarks(route, false).features).toEqual([mark(route, 2), mark(route, 3)]);
});

it('marks each manual target, also the next one', () => {
  let route = routeInFlight(aat(11), { ...values(), manualTargets: [11, 13] })!;
  let next = mark(route, 1, { next: true, manual: true });
  let last = mark(route, 3, { manual: true });
  expect(targetMarks(route, true).features).toEqual([next, mark(route, 2), last]);
  let later = mark(route, 1, { manual: true });
  expect(targetMarks(route, false).features).toEqual([later, mark(route, 2), last]);
});

it('marks the target of the area with the open details', () => {
  let route = routeInFlight(aat(11), values())!;
  let next = mark(route, 1, { next: true, selected: true });
  expect(targetMarks(route, true, 11).features).toEqual([next, mark(route, 2), mark(route, 3)]);
  let later = mark(route, 2, { selected: true });
  expect(targetMarks(route, true, 12).features).toEqual([later, mark(route, 3)]);
});

it('does not mark an area with open details before the next point', () => {
  let route = routeInFlight(aat(12, 2), values())!;
  expect(targetMarks(route, true, 11).features).toEqual([mark(route, 3)]);
});

it.each([
  { state: 'on the task', target: 12, reachedCount: 2, areas: [1, 2, 3] },
  { state: 'after a skipped area', target: 13, reachedCount: 2, areas: [1, 3] },
  { state: 'after the finish', target: null, reachedCount: 3, areas: [1, 2] },
])('has the lines of equal distance $state', ({ target, reachedCount, areas }) => {
  let route = routeInFlight(aat(target, reachedCount), values())!;
  let lines = areas.flatMap((index) => {
    let [before, place, after] = route.places.slice(index - 1);
    let area = PLACES[index];
    let center = [area.longitudeDegrees, area.latitudeDegrees];
    return equalDistanceLine(AAT_ZONES.turnpoint, 0, center, [before, place, after]);
  });
  expect(lines.length).toBeGreaterThanOrEqual(areas.length);
  expect(equalDistanceLines(route).coordinates).toHaveLength(lines.length);
  let ends = equalDistanceLines(route).coordinates.map((line) => line[0][1]);
  expect(ends).toEqual(lines.map((line) => expect.closeTo(line[0][1], 6)));
});
