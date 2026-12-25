import { describe, expect, it } from 'vitest';

import { graphWindow, splitAtGaps, withClimb } from './altitude-graph';

function sample(seconds: number, altitudeMeters = 1000, sourceChanges = 0) {
  return { milliseconds: seconds * 1000, altitudeMeters, sourceChanges };
}

describe('graphWindow', () => {
  it.each([
    [0, 2],
    [120, 2],
    [121, 5],
    [300, 5],
    [301, 10],
    [600, 10],
  ])('shows an altitude from %i seconds ago in a window of %i minutes', (seconds, minutes) => {
    expect(graphWindow(seconds * 1000)).toBe(minutes * 60_000);
  });
});

describe('splitAtGaps', () => {
  it('starts a new part after more than 20 seconds without an altitude', () => {
    let samples = [sample(0), sample(20), sample(40.1), sample(41)];

    expect(splitAtGaps(samples)).toEqual([samples.slice(0, 2), samples.slice(2)]);
  });

  it('starts a new part when the altitude source changes', () => {
    let samples = [sample(0), sample(1), sample(2, 1080, 1), sample(3, 1081, 1)];

    expect(splitAtGaps(samples)).toEqual([samples.slice(0, 2), samples.slice(2)]);
  });

  it('has no parts without altitudes', () => {
    expect(splitAtGaps([])).toEqual([]);
  });
});

describe('withClimb', () => {
  it('gives the average climb from 13 seconds before to 13 seconds after each altitude', () => {
    let altitudes = [1000, 1000, 1000, 1026, 1052, 1052];
    let part = altitudes.map((altitude, index) => sample(index * 13, altitude));

    expect(withClimb(part).map(({ climb }) => climb)).toEqual([0, 0, 1, 2, 1, 0]);
  });

  it('uses the altitudes beside it when they are more than 13 seconds away', () => {
    let part = [0, 15, 35, 50].map((seconds) => sample(seconds, 1000 + 2 * seconds));

    expect(withClimb(part).map(({ climb }) => climb)).toEqual([2, 2, 2, 2]);
  });

  it('gives no climb for a single altitude', () => {
    expect(withClimb([sample(0)]).map(({ climb }) => climb)).toEqual([0]);
  });
});
