import { expect, it } from 'vitest';

import { altitudeAt } from './altitude-profile';

const points = [
  { unixMilliseconds: 10_000, altitudeMeters: 200 },
  { unixMilliseconds: 20_000, altitudeMeters: 300 },
  { unixMilliseconds: 40_000, altitudeMeters: 100 },
];

it.each([
  [9_999, null],
  [10_000, 200],
  [15_000, 250],
  [20_000, 300],
  [35_000, 150],
  [40_000, 100],
  [50_000, 100],
])('returns the altitude at %i ms', (unixMilliseconds, altitude) => {
  let profile = { start: 0, end: 50_000, firstFix: 5_000, points, engineRuns: [] };
  expect(altitudeAt(profile, unixMilliseconds)).toBe(altitude);
});

it('has no altitude in a file without altitudes', () => {
  let profile = { start: 0, end: 50_000, firstFix: 0, points: [], engineRuns: [] };
  expect(altitudeAt(profile, 10_000)).toBeNull();
});
