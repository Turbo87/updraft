import { describe, expect, it } from 'vitest';

import { LS8_SPEEDS, NO_SPEEDS } from '#lib/aircraft.fixture.js';
import { speedWarning, vneWarning } from './speed-warnings.js';

describe('speedWarning', () => {
  it('accepts speeds that fit and missing speeds', () => {
    for (let kind of Object.keys(LS8_SPEEDS) as (keyof typeof LS8_SPEEDS)[]) {
      if (kind === 'vne') continue;
      expect(speedWarning(LS8_SPEEDS, kind)).toBeUndefined();
      expect(speedWarning(NO_SPEEDS, kind)).toBeUndefined();
    }
    // Some flight manuals have a VA below VRA.
    expect(speedWarning({ ...LS8_SPEEDS, va: 40 }, 'va')).toBeUndefined();
  });

  it('finds a speed above VNE', () => {
    expect(speedWarning({ ...LS8_SPEEDS, va: 90 }, 'va')).toBe('Higher than VNE');
    let stallSpeed = { speedMetersPerSecond: 90, massKilograms: null };
    expect(speedWarning({ ...LS8_SPEEDS, stallSpeed }, 'stallSpeed')).toBe('Higher than VNE');
  });

  it('finds an approach speed that is not above the stall speed', () => {
    let speeds = { ...LS8_SPEEDS, minApproach: LS8_SPEEDS.stallSpeed!.speedMetersPerSecond };
    expect(speedWarning(speeds, 'minApproach')).toBe('Not higher than the stall speed');
  });
});

describe('vneWarning', () => {
  function vne(...speeds: number[]) {
    let table = speeds.map((speedMetersPerSecond, index) => ({
      altitudeMeters: 3000 + index * 1000,
      speedMetersPerSecond,
    }));
    return { speedMetersPerSecond: 70, constantUpToMeters: null, table };
  }

  it('finds a speed that increases with the altitude', () => {
    expect(vneWarning(vne())).toBeUndefined();
    expect(vneWarning(vne(70, 65, 65))).toBeUndefined();
    let warning = 'The table has a higher speed at a higher altitude';
    expect(vneWarning(vne(71, 65))).toBe(warning);
    expect(vneWarning(vne(65, 66))).toBe(warning);
  });
});
