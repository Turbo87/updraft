import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';

import { expect, it } from 'vitest';

import { localTime, publishedTaskFixture } from '#lib/task/task.fixture.js';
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

it('has one place for each point and the index of the next point', () => {
  let route = routeInFlight(aat(12), { route: PLACES });
  // The legs across the antimeridian stay short.
  expect(route?.places.map(([longitude]) => longitude)).toEqual([179, 180.5, 181, 179.5, 179]);
  expect(route?.nextIndex).toBe(2);
  expect(routeInFlight(aat(null, 5), { route: PLACES })?.nextIndex).toBe(5);
});

it('is missing in a racing task and while the values belong to another task', () => {
  expect(routeInFlight(aat(12), { route: [] })).toBeNull();
  expect(routeInFlight(aat(12), { route: PLACES.slice(1) })).toBeNull();
  expect(routeInFlight(publishedTaskFixture(), { route: [] })).toBeNull();
});

it.each([
  { state: 'before the start', target: 10, marked: [1, 2, 3] },
  { state: 'on the task', target: 12, marked: [3] },
  { state: 'on the way to the finish', target: 14, marked: [] },
  { state: 'after the finish', target: null, marked: [] },
])('marks the targets after the next one $state', ({ target, marked }) => {
  let route = routeInFlight(aat(target, 5), { route: PLACES })!;
  let places = marked.map((index) => route.places[index]);
  expect(targetMarks(route, true).coordinates).toEqual(places);
});

it('also marks the next target while the pilot flies to another place', () => {
  let route = routeInFlight(aat(12, 2), { route: PLACES })!;
  expect(targetMarks(route, false).coordinates).toEqual(route.places.slice(2, 4));
});

it.each([
  { state: 'on the task', target: 12, reachedCount: 2, areas: [1, 2, 3] },
  { state: 'after a skipped area', target: 13, reachedCount: 2, areas: [1, 3] },
  { state: 'after the finish', target: null, reachedCount: 3, areas: [1, 2] },
])('has the lines of equal distance $state', ({ target, reachedCount, areas }) => {
  let route = routeInFlight(aat(target, reachedCount), { route: PLACES })!;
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
