import type { RoutePoint } from './flight-route';

import { expect, it } from 'vitest';

import { fitRoute, routeLines, routePoints } from './flight-route';

const METERS_PER_DEGREE = 111_320;

type TimedPosition = Omit<RoutePoint, 'inGap'>;

/** Returns a position at 0° north, so that both axes have the same scale. */
function position(seconds: number, eastMeters: number, northMeters = 0): TimedPosition {
  let coordinates: [number, number] = [
    eastMeters / METERS_PER_DEGREE,
    northMeters / METERS_PER_DEGREE,
  ];
  return { milliseconds: seconds * 1000, coordinates };
}

/** Returns the positions of a glide to the east with 30 m/s. */
function glide(...seconds: number[]): TimedPosition[] {
  return seconds.map((seconds) => position(seconds, 30 * seconds));
}

it('replaces circles with their drift', () => {
  let circles = Array.from({ length: 1201 }, (_, seconds) => {
    let angle = (seconds / 24) * 2 * Math.PI;
    return position(seconds, 3 * seconds + 150 * Math.sin(angle), 150 * Math.cos(angle));
  });
  let route = routePoints([circles]);

  expect(route[0]).toEqual({ ...circles[0], inGap: false });
  expect(route.at(-1)).toEqual({ ...circles.at(-1), inGap: false });
  let distances = route.slice(6, -7).map(({ milliseconds, coordinates: [east, north] }) => {
    let drift = (3 * milliseconds) / 1000;
    return Math.hypot(east * METERS_PER_DEGREE - drift, north * METERS_PER_DEGREE);
  });
  expect(distances).toHaveLength(48);
  expect(Math.max(...distances)).toBeLessThan(5);
});

it('has a point each 20 seconds, independent of the number of positions', () => {
  let route = routePoints([glide(0, 7, 500, 510)]);

  expect(route.map(({ milliseconds }) => milliseconds / 1000)).toEqual([
    ...Array.from({ length: 26 }, (_, index) => 20 * index),
    510,
  ]);
  for (let { milliseconds, coordinates } of route) {
    expect(coordinates[0] * METERS_PER_DEGREE).toBeCloseTo((30 * milliseconds) / 1000, 6);
  }
});

it('marks only the gaps of more than 5 minutes', () => {
  let gap = (points: RoutePoint[]) =>
    points.filter(({ inGap }) => inGap).map(({ milliseconds }) => milliseconds / 1000);

  expect(gap(routePoints([glide(0, 100), glide(400, 500)]))).toEqual([]);
  let long = gap(routePoints([glide(0, 100), glide(401, 500)]));
  expect([long[0], long.at(-1)]).toEqual([120, 400]);
  // The shell omits the positions of a steady flight, so this is not a gap.
  expect(gap(routePoints([glide(0, 100, 500)]))).toEqual([]);
});

it('returns the same points for a later start', () => {
  let track = glide(0, 300, 700, 701, 1300).map((point, index) => {
    return { ...point, coordinates: [point.coordinates[0], index % 2] as [number, number] };
  });
  let parts = [track.slice(0, 2), track.slice(2)];
  let complete = routePoints(parts);

  for (let from of [0, 3, 40]) expect(routePoints(parts, from)).toEqual(complete.slice(from));
});

it('returns a single point for a single position', () => {
  let [start] = glide(0);
  expect(routePoints([[start!]])).toEqual([{ ...start, inGap: false }]);
});

it('splits the route into lines with an increasing progress and separate gaps', () => {
  let point = (degrees: number, inGap = false): RoutePoint => {
    return { milliseconds: degrees * 1000, coordinates: [degrees, 0], inGap };
  };
  let summary = (points: RoutePoint[], startProgress: number) =>
    routeLines(points, startProgress).features.map(({ geometry, properties }) => {
      let { progress, inGap } = properties;
      return [progress, inGap, ...geometry.coordinates.map(([longitude]) => longitude)];
    });
  let points = [point(0), point(50), point(50.1), point(60, true), point(80, true), point(100)];

  expect(summary(points, 0)).toEqual([
    [0.5, false, 0, 50, 50.1],
    [0.6, true, 50.1, 60],
    [0.8, true, 60, 80],
    [1, true, 80, 100],
  ]);
  expect(summary(points, 1)).toEqual([
    [1, false, 0, 50, 50.1],
    [1, true, 50.1, 60, 80, 100],
  ]);
  expect(summary([point(0)], 0)).toEqual([]);
  expect(summary([point(0), point(0)], 0)).toEqual([[1, false, 0, 0]]);
});

it('fits the whole route into the middle of the map area', () => {
  let route = (longitude: number, latitude: number): RoutePoint[] =>
    routePoints([
      [
        { milliseconds: 0, coordinates: [0, 0] },
        { milliseconds: 1000, coordinates: [longitude, latitude] },
      ],
    ]);

  // The world is 512 pixels wide at zoom 0, so 45° are 64 pixels.
  let { points, zoom } = fitRoute(route(45, 0), { width: 128, height: 100 });
  expect(zoom).toBeCloseTo(1, 9);
  expect(points.map(({ x, y }) => [Math.round(x), y])).toEqual([
    [0, 50],
    [128, 50],
  ]);
  expect(fitRoute(route(0, 1), { width: 1, height: 364 }).zoom).toBeCloseTo(8, 2);
  // A camera fit has the same limit.
  expect(fitRoute(route(0, 0), { width: 300, height: 300 }).zoom).toBeCloseTo(12, 9);
});
