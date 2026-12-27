import type { ReceivedAltitude } from '#lib/map/traffic-trail.js';

import { describe, expect, it } from 'vitest';

import { splitAtGaps } from './altitude-graph';
import { recordedAltitudes } from './recorded-altitudes';

function sample(seconds: number, altitudeMeters = 1000) {
  return { milliseconds: seconds * 1000, altitudeMeters };
}

function received(seconds: number, overrides: Partial<ReceivedAltitude> = {}): ReceivedAltitude {
  return { ...sample(seconds), sourceChanges: 3, source: 'ogn', ...overrides };
}

describe('recordedAltitudes', () => {
  it('adds omitted altitudes at intervals of at most 1 second', () => {
    let parts = [[sample(0, 1000), sample(1, 1010), sample(2.5, 1030)]];

    expect(recordedAltitudes(parts, received(10))).toEqual([
      { ...sample(0, 1000), sourceChanges: 3 },
      { ...sample(1, 1010), sourceChanges: 3 },
      { ...sample(1.75, 1020), sourceChanges: 3 },
      { ...sample(2.5, 1030), sourceChanges: 3 },
    ]);
  });

  it('has the 10 minutes before the first received altitude', () => {
    let altitudes = recordedAltitudes([[sample(0), sample(1000)]], received(700));

    expect(altitudes).toHaveLength(600);
    expect(altitudes[0]).toMatchObject(sample(100));
    expect(altitudes.at(-1)).toMatchObject(sample(699));
  });

  it('has no altitudes in the gaps between the parts', () => {
    let parts = [[sample(0), sample(1)], [sample(100)], [sample(200), sample(201)]];
    let seconds = recordedAltitudes(parts, received(210)).map((it) => it.milliseconds / 1000);

    expect(seconds).toEqual([0, 1, 100, 200, 201]);
  });

  it('continues with altitudes from WeGlide Live, but not with altitudes from another source', () => {
    let partCount = (source: ReceivedAltitude['source']) => {
      let first = received(3, { source });
      return splitAtGaps([...recordedAltitudes([[sample(0), sample(2)]], first), first]).length;
    };

    expect(partCount('ogn')).toBe(1);
    expect(partCount('direct')).toBe(2);
  });
});
