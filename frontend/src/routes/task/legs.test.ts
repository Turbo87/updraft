import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { describe, expect, it } from 'vitest';

import { taskLegs } from './legs';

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
    expect(taskLegs(task(lizardPoint, dunnetHead, lizardPoint))).toEqual([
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
    expect(taskLegs(task([50, 179.5], [50, -179.5]))).toEqual([
      {
        distanceMeters: expect.closeTo(71_695.219606, 6),
        bearingDegrees: expect.closeTo(89.616974, 6),
      },
    ]);
  });

  it('has no leg before the second point', () => {
    expect(taskLegs(task())).toEqual([]);
    expect(taskLegs(task([50, 6]))).toEqual([]);
  });
});
