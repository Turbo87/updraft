import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';

import { describe, expect, it } from 'vitest';

import { taskLegs } from './legs';
import { RACING_ZONES, zoneFixture } from './zones.fixture';

/** The distances of these zones end at the center of the finish. */
const ZONES = { ...RACING_ZONES, finish: zoneFixture({ r1Meters: 5_000 }) };
/** A cylinder of 5 km whose distances end at its edge. */
const TO_EDGE = zoneFixture({ r1Meters: 5_000, distanceToEdge: true });

function task(...positions: [latitude: number, longitude: number][]): TaskPoint[] {
  return positions.map(([latitudeDegrees, longitudeDegrees], id) => {
    let target = { name: `Point ${id}`, latitudeDegrees, longitudeDegrees, elevationMeters: 0 };
    return { id, target: { type: 'waypoint', ...target } };
  });
}

describe('taskLegs()', () => {
  it('has the same distances and directions as the core', () => {
    let lizardPoint: [number, number] = [50.06632, -5.71475];
    let dunnetHead: [number, number] = [58.64402, -3.07009];

    // `updraft_geo` tests the same distance. The directions also come from this crate.
    expect(taskLegs(task(lizardPoint, dunnetHead, lizardPoint), ZONES)).toEqual([
      {
        distanceMeters: expect.closeTo(969_954.166314, 6),
        bearingDegrees: expect.closeTo(9.1418775, 6),
      },
      {
        distanceMeters: expect.closeTo(969_954.166314, 6),
        bearingDegrees: expect.closeTo(191.2972204, 6),
      },
    ]);
  });

  it('takes the short way across the antimeridian', () => {
    expect(taskLegs(task([50, 179.5], [50, -179.5]), ZONES)).toEqual([
      {
        distanceMeters: expect.closeTo(71_695.219606, 6),
        bearingDegrees: expect.closeTo(89.616974, 6),
      },
    ]);
  });

  it('ends the last leg at the edge of the finish cylinder', () => {
    let points = task([50, 6], [50, 7], [50, 8]);
    let lengths = (points: TaskPoint[], finish = TO_EDGE) =>
      taskLegs(points, { ...ZONES, finish }).map((leg) => leg.distanceMeters);
    let [first, last] = lengths(points, ZONES.finish);
    expect(lengths(points)).toEqual([first, last - 5_000]);
    // Only the zone of the finish counts, and its own zone replaces that of the rule set.
    let [start, turnpoint, finish] = points;
    let ownZones = [
      { ...start, zone: TO_EDGE },
      { ...turnpoint, zone: TO_EDGE },
    ];
    expect(lengths([...ownZones, { ...finish, zone: zoneFixture() }])).toEqual([first, last]);

    // The last turnpoint is inside of the finish cylinder.
    expect(lengths(task([50, 6], [50, 7], [50.01, 7]))).toEqual([first, 0]);
  });

  it('ignores the edge of a finish that is not a cylinder', () => {
    let points = task([50, 6], [50, 7]);
    let length = (values: Partial<Zone>) =>
      taskLegs(points, { ...ZONES, finish: { ...TO_EDGE, ...values } })[0].distanceMeters;
    let toCenter = length({ distanceToEdge: false });
    let ring = { r2Meters: 500 };
    for (let values of [{ line: true }, { a1Degrees: 45 }, ring]) {
      expect(length(values)).toBe(toCenter);
    }
    expect(length({ ...ring, a2Degrees: 180 })).toBe(toCenter - 5_000);
  });

  it('has no leg before the second point', () => {
    expect(taskLegs(task(), ZONES)).toEqual([]);
    expect(taskLegs(task([50, 6]), ZONES)).toEqual([]);
  });
});
