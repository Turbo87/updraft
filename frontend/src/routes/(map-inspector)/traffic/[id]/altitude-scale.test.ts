import { describe, expect, it } from 'vitest';

import { convertAltitude } from '#lib/units.js';
import { AltitudeScale } from './altitude-scale';

const FEET_PER_METER = convertAltitude(1, 'ft');

function scale(altitudes: number[], unitsPerMeter = 1) {
  return new AltitudeScale().update(altitudes, [], unitsPerMeter);
}

describe('the lines', () => {
  it('have round values in meters', () => {
    expect(scale([1010, 1400])).toEqual({
      low: 950,
      high: 1450,
      lines: [1000, 1200, 1400],
      showsOwnship: false,
    });
  });

  it('have round values in feet', () => {
    let { lines } = scale([1010, 1400], FEET_PER_METER);

    expect(lines.map((line) => Math.round(line * FEET_PER_METER))).toEqual([3600, 4000, 4400]);
  });

  it('are not at the edge, where a label would touch the times', () => {
    let { low, high, lines } = scale([1024, 1290]);

    expect({ low, high, lines }).toEqual({ low: 1000, high: 1325, lines: [1100, 1200, 1300] });
  });
});

describe('the range', () => {
  it('has at least 200 m, so that level flight is almost flat', () => {
    let { low, high } = scale([1000, 1003]);

    expect({ low, high }).toEqual({ low: 900, high: 1112.5 });
  });

  it('stays while the altitudes fit in it and use at least half of it', () => {
    let axis = new AltitudeScale();
    let first = axis.update([1010, 1400], [], 1);

    expect(axis.update([1010, 1440], [], 1)).toEqual(first);
    expect(axis.update([1150, 1400], [], 1)).toEqual(first);
    // Level flight counts as 200 m, so it keeps a scale of 400 m.
    let level = new AltitudeScale();
    let before = level.update([1020, 1320], [], 1);
    expect(before.high - before.low).toBe(400);
    expect(level.update([1190, 1200], [], 1)).toEqual(before);

    expect(axis.update([1160, 1400], [], 1)).not.toEqual(first);
    expect(axis.update([1160, 1600], [], 1).high).toBeGreaterThan(1600);
  });
});

describe('the ownship', () => {
  it('shows while both lines need at most 2 times the range of the target', () => {
    let shows = (ownship: number) =>
      new AltitudeScale().update([1000, 1400], [ownship], 1).showsOwnship;

    expect(shows(600)).toBe(true);
    expect(shows(599)).toBe(false);
    expect(shows(1800)).toBe(true);
    expect(shows(1801)).toBe(false);
  });

  it('counts the range of a target in level flight as 150 m', () => {
    let shows = (ownship: number) =>
      new AltitudeScale().update([1000, 1000], [ownship], 1).showsOwnship;

    expect(shows(1300)).toBe(true);
    expect(shows(1301)).toBe(false);
  });

  it('hides only above 2.5 times the range, so that it does not blink', () => {
    let axis = new AltitudeScale();
    let shows = (ownship: number) => axis.update([1000, 1400], [ownship], 1).showsOwnship;

    expect(shows(600)).toBe(true);
    expect(shows(400)).toBe(true);
    expect(shows(399)).toBe(false);
    expect(shows(400)).toBe(false);
    expect(shows(600)).toBe(true);
  });

  it('extends the range only while it shows', () => {
    expect(new AltitudeScale().update([1000, 1400], [700], 1).low).toBeLessThan(700);
    expect(new AltitudeScale().update([1000, 1400], [100], 1).low).toBeGreaterThan(900);
  });
});
