import type { Position } from 'geojson';
import type { Zone } from '#lib/protocol/generated/Zone.js';

import { expect, it } from 'vitest';

import { legBetween, totalDistance } from '#lib/task/legs.js';
import { zoneFixture } from '#lib/task/zones.fixture.js';
import { equalDistanceLine } from './equal-distance';
import { destination } from './task-zones';

const CENTER: Position = [10, 50];
const CYLINDER = zoneFixture({ r1Meters: 20_000 });

/** Returns the place at a bearing and a distance in km from the center of the area. */
function at(bearing: number, kilometers: number): Position {
  return destination(CENTER, kilometers * 1000, bearing);
}

/** Returns the length of the way through these places in meters. */
function way(...places: Position[]): number {
  return totalDistance(places.slice(1).map((place, index) => legBetween(places[index], place)));
}

/** Returns the distance from the center of the area in meters. */
function fromCenter(place: Position): number {
  return way(CENTER, place);
}

/** Returns the lines in an area that opens to the north. */
function lines(route: [Position, Position, Position], zone: Zone = CYLINDER): Position[][] {
  return equalDistanceLine(zone, 0, CENTER, route);
}

it('has the places with the same task distance from edge to edge of the area', () => {
  let [before, place, after] = [at(200, 150), at(20, 8), at(120, 200)] as const;
  let [line, ...others] = lines([before, place, after]);
  expect(others).toEqual([]);
  for (let other of line) {
    expect(way(before, other, after)).toBeCloseTo(way(before, place, after), -1);
    expect(fromCenter(other)).toBeLessThan(20_001);
  }
  expect(fromCenter(line[0])).toBeCloseTo(20_000, -1);
  expect(fromCenter(line.at(-1)!)).toBeCloseTo(20_000, -1);
  // The line goes through the place, and its positions are close together.
  expect(Math.min(...line.map((other) => way(place, other)))).toBeLessThan(1000);
  let steps = line.slice(1).map((to, index) => way(line[index], to));
  expect(Math.max(...steps)).toBeLessThan(2000);
});

it('has both sides of a narrow ellipse', () => {
  let route: [Position, Position, Position] = [at(180, 100), at(90, 10), at(0, 100)];
  let bearings = lines(route).map((line) => {
    let middle = line[Math.floor(line.length / 2)];
    return legBetween(CENTER, middle).bearingDegrees;
  });
  expect(bearings.map((bearing) => Math.round(bearing / 10) * 10).sort()).toEqual([270, 90]);
});

it('is one line around the end of an ellipse and one ring in a large area', () => {
  // The place is behind the next one.
  let [line, ...others] = lines([at(180, 100), at(0, 12), at(0, 8)]);
  expect(others).toEqual([]);
  expect(line.length).toBeGreaterThan(10);

  let place = at(0, 10);
  let [ring, ...otherRings] = lines([CENTER, place, CENTER]);
  expect(otherRings).toEqual([]);
  expect(way(ring[0], ring.at(-1)!)).toBeLessThan(1);
  for (let other of ring) expect(fromCenter(other)).toBeCloseTo(10_000, 0);
});

it('stays inside of a sector and outside of its inner radius', () => {
  let sector = { ...CYLINDER, a1Degrees: 45, r2Meters: 5000 };
  let route: [Position, Position, Position] = [at(180, 100), at(0, 10), at(170, 100)];
  let [line, ...others] = lines(route, sector);
  expect(others).toEqual([]);
  let ends = [line[0], line.at(-1)!].map((place) => legBetween(CENTER, place).bearingDegrees);
  expect(ends.map((bearing) => Math.round(bearing)).sort()).toEqual([315, 45]);

  // The line crosses the hole of a ring.
  let ring = { ...CYLINDER, r2Meters: 12_000 };
  let pieces = lines([at(180, 100), at(90, 15), at(170, 100)], ring);
  expect(pieces).toHaveLength(2);
  for (let place of pieces.flat()) expect(fromCenter(place)).toBeGreaterThan(11_999);
});

it('goes through a place in a narrow part of the area', () => {
  let keyhole = zoneFixture({ r1Meters: 30_000, a1Degrees: 45, r2Meters: 500, a2Degrees: 180 });
  for (let kilometers of [50, 80, 90, 120]) {
    let after = at((Math.atan2(kilometers, -80) * 180) / Math.PI, Math.hypot(kilometers, 80));
    let [line, ...others] = lines([at(217, 100), CENTER, after], keyhole);
    expect(others).toEqual([]);
    expect(way(line[0], line.at(-1)!)).toBeCloseTo(1000, -1);
  }
});

it('is missing on the direct way and without an outer limit', () => {
  expect(lines([at(180, 100), CENTER, at(0, 100)])).toEqual([]);
  // The places before the area and in it can be the same.
  expect(lines([CENTER, CENTER, at(0, 100)])).toEqual([]);
  let unlimited = { ...CYLINDER, r1Meters: null, a1Degrees: 45 };
  expect(lines([at(180, 100), at(0, 10), at(170, 100)], unlimited)).toEqual([]);
});
