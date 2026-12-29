import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';

import { Geodesic } from 'geographiclib-geodesic';
import { afterEach, describe, expect, it } from 'vitest';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { distanceRange, distanceText } from './distance-range';
import { legBetween, taskLegs, totalDistance } from './legs';
import { AAT_ZONES, zoneFixture } from './zones.fixture';

type Place = { latitudeDegrees: number; longitudeDegrees: number };

const HOME = { latitudeDegrees: 50, longitudeDegrees: 7 };

/** The zones of an AAT whose range ends at the center of the finish. */
const ZONES = { ...AAT_ZONES, finish: zoneFixture() };

afterEach(() => applyLocaleSetting('en'));

/** Returns the place at a distance in kilometers and a true bearing from another one. */
function placeFrom({ latitudeDegrees, longitudeDegrees }: Place, km: number, bearing: number) {
  let { lat2, lon2 } = Geodesic.WGS84.Direct(latitudeDegrees, longitudeDegrees, bearing, km * 1000);
  return { latitudeDegrees: lat2!, longitudeDegrees: lon2! };
}

/** Returns the distance between two places in kilometers. */
function distance(from: Place, to: Place): number {
  let [a, b] = [from, to].map((place) => [place.longitudeDegrees, place.latitudeDegrees]);
  return legBetween(a, b).distanceMeters / 1000;
}

/** Returns a task from a start over areas to a finish. */
function task(start: Place, areas: [place: Place, zone?: Zone][], finish: Place): TaskPoint[] {
  let points: [place: Place, zone?: Zone][] = [[start], ...areas, [finish]];
  return points.map(([place, zone], id) => ({
    id,
    target: { type: 'mapPosition', ...place },
    zone,
  }));
}

/** Returns the range in kilometers with a precision of 10 m. */
function range(points: TaskPoint[], zones = ZONES): [shortest: number, longest: number] {
  let { shortestMeters, longestMeters } = distanceRange(points, zones);
  let km = (meters: number) => Math.round(meters / 10) / 100;
  return [km(shortestMeters), km(longestMeters)];
}

/** Returns the range of a task to one area at a distance of 100 km in the north of the start, and back. */
function outAndReturn(zone: Partial<Zone>) {
  return range(task(HOME, [[placeFrom(HOME, 100, 0), zoneFixture(zone)]], HOME));
}

describe('distanceRange()', () => {
  it('turns at the near and at the far edge of a cylinder', () => {
    expect(outAndReturn({ r1Meters: 20_000 })).toEqual([160, 240]);
  });

  it('turns at the inner and at the outer edge of a sector', () => {
    let sector = { r1Meters: 40_000, a1Degrees: 45 };
    expect(outAndReturn(sector)).toEqual([200, 280]);
    expect(outAndReturn({ ...sector, r2Meters: 10_000, a2Degrees: 180 })).toEqual([180, 280]);

    // The nearest places are the two ends of the inner arc.
    let side = 10 * Math.SQRT1_2;
    let [shortest, longest] = outAndReturn({ ...sector, r2Meters: 10_000 });
    expect(shortest).toBeCloseTo(2 * Math.hypot(100 + side, side), 1);
    expect(longest).toBe(280);
  });

  it('turns at the side of a sector', () => {
    // The sector opens to the east. Its nearest place is on the side to the south-east.
    let sector = zoneFixture({ style: 'fixed', a12Degrees: 270, a1Degrees: 45, r1Meters: 30_000 });
    let [shortest] = range(task(HOME, [[placeFrom(HOME, 20, 0), sector]], HOME));
    expect(shortest).toBeCloseTo(2 * 20 * Math.SQRT1_2, 1);
  });

  it('goes straight through an area on the way', () => {
    let area = zoneFixture({ r1Meters: 20_000 });
    let [shortest, longest] = range(
      task(HOME, [[placeFrom(HOME, 100, 0), area]], placeFrom(HOME, 200, 0)),
    );
    expect(shortest).toBe(200);
    expect(longest).toBeCloseTo(2 * Math.hypot(100, 20), 1);
  });

  it('finds the best places of several areas together', () => {
    let centers = [placeFrom(HOME, 100, 0), placeFrom(HOME, 80, 60)];
    let points = task(
      HOME,
      centers.map((center): [Place, Zone] => [center, zoneFixture({ r1Meters: 20_000 })]),
      HOME,
    );

    // This compares all pairs of places at the edges, with a step of 2°.
    let edges = centers.map((center) =>
      Array.from({ length: 180 }, (_, step) => placeFrom(center, 20, 2 * step)),
    );
    let toHome = edges.map((edge) => edge.map((place) => distance(HOME, place)));
    let routes = edges[0].flatMap((from, a) =>
      edges[1].map((to, b) => toHome[0][a] + distance(from, to) + toHome[1][b]),
    );
    let [shortest, longest] = range(points);
    expect(shortest).toBeCloseTo(Math.min(...routes), 1);
    expect(longest).toBeCloseTo(Math.max(...routes), 1);
  });

  it('counts places inside of an area', () => {
    let area = (r1Meters: number) => zoneFixture({ r1Meters });
    expect(range(task(HOME, [[HOME, area(20_000)]], HOME))).toEqual([0, 40]);

    // The place in the first area is also inside of the two others.
    let place = placeFrom(HOME, 100, 0);
    let areas = [10_000, 30_000, 10_000].map((r1): [Place, Zone] => [place, area(r1)]);
    expect(range(task(HOME, areas, HOME))[0]).toBe(180);
  });

  it('does not count places inside of the minimum distance of an area', () => {
    let rings = [
      { a1Degrees: 180 },
      { a1Degrees: 45, style: 'fixed', a12Degrees: 0 },
      { a1Degrees: 45, style: 'fixed', a12Degrees: 180 },
    ] as const;
    for (let ring of rings) {
      let zone = zoneFixture({ ...ring, r1Meters: 50_000, r2Meters: 20_000 });
      expect(range(task(HOME, [[HOME, zone]], HOME))).toEqual([40, 100]);
    }
  });

  it('counts only the center of an area without an outer limit', () => {
    expect(outAndReturn({ r1Meters: null, a1Degrees: 45, r2Meters: 500, a2Degrees: 180 })).toEqual([
      200, 200,
    ]);
  });

  it('ends at the edge of the finish cylinder', () => {
    let toEdge = (r1Meters: number) => zoneFixture({ r1Meters, distanceToEdge: true });
    let zones = { ...ZONES, finish: toEdge(5_000) };
    let points = task(HOME, [[placeFrom(HOME, 100, 0)]], HOME);
    expect(range(points, zones)).toEqual([155, 235]);
    expect(range(task(HOME, [], placeFrom(HOME, 100, 0)), zones)).toEqual([95, 95]);

    // A part of the area is inside of the finish cylinder. The route is 0 there, and never negative.
    let near = task(HOME, [[placeFrom(HOME, 30, 0), zoneFixture({ r1Meters: 10_000 })]], HOME);
    expect(range(near, { ...ZONES, finish: toEdge(25_000) })).toEqual([20, 55]);
  });

  it('is the total distance without an area', () => {
    let points = task(HOME, [], placeFrom(HOME, 500, 60));
    expect(range(points)).toEqual([500, 500]);
    expect(totalDistance(taskLegs(points, ZONES))).toBeCloseTo(500_000, 3);
  });

  it('takes the short way across the antimeridian', () => {
    let start = { latitudeDegrees: 0, longitudeDegrees: 179.9 };
    let area = zoneFixture({ r1Meters: 20_000 });
    expect(range(task(start, [[placeFrom(start, 100, 90), area]], start))).toEqual([160, 240]);
  });

  it('is empty before the second point', () => {
    expect(range([])).toEqual([0, 0]);
    expect(range(task(HOME, [], HOME).slice(0, 1))).toEqual([0, 0]);
  });
});

describe('distanceText()', () => {
  let turnpoint = placeFrom(HOME, 100, 0);
  let points = task(HOME, [[turnpoint]], HOME);

  it('shows the range of an AAT', () => {
    expect(distanceText(points, 'aat', ZONES, 'km')).toBe('160–240\u00a0km');
    expect(distanceText(points, 'aat', ZONES, 'nm')).toBe('86–130\u00a0nm');

    applyLocaleSetting('de');
    let atHome = task(HOME, [[HOME]], HOME);
    expect(distanceText(atHome, 'aat', ZONES, 'km')).toBe('0,0–40\u00a0km');
  });

  it('shows one distance for a racing task and for an AAT without an area', () => {
    expect(distanceText(points, 'racing', ZONES, 'km')).toBe('200\u00a0km');
    let goalFlight = task(HOME, [], turnpoint);
    expect(distanceText(goalFlight, 'aat', ZONES, 'km')).toBe('100\u00a0km');
  });
});
