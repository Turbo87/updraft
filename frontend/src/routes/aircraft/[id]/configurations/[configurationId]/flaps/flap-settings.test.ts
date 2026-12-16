import type { FlapSetting } from '#lib/protocol/generated/FlapSetting.js';

import { describe, expect, it } from 'vitest';

import { JS3_FLAPS } from '#lib/aircraft.fixture.js';
import { bestUpTo, flapWarning } from './flap-settings.js';

/** Returns a setting with speeds in km/h. */
function setting(name: string, bestFrom: number | null, max: number | null): FlapSetting {
  return {
    name,
    bestFromMetersPerSecond: bestFrom && bestFrom / 3.6,
    maxMetersPerSecond: max && max / 3.6,
  };
}

describe('bestUpTo', () => {
  it('returns the start of the next faster setting with a known best speed', () => {
    let settings = [setting('-1', 85, 160), setting('0', null, 160), setting('+1', 75, 160)];
    expect(bestUpTo(settings, 0)).toBeNull();
    expect(bestUpTo(settings, 1)).toBeNull();
    expect(bestUpTo(settings, 2)).toBe(85 / 3.6);
  });

  it('does not depend on the order of the list', () => {
    let settings = [setting('+1', 75, 160), setting('-1', 85, 160), setting('0', 80, 160)];
    let ends = settings.map((_, index) => bestUpTo(settings, index));
    expect(ends).toEqual([80 / 3.6, null, 85 / 3.6]);
  });
});

describe('flapWarning', () => {
  it('accepts speeds that fit in any order', () => {
    for (let settings of [JS3_FLAPS.settings, JS3_FLAPS.settings.toReversed()]) {
      for (let index of settings.keys()) {
        expect(flapWarning(settings, index, 280 / 3.6)).toBeUndefined();
        expect(flapWarning(settings, index, null)).toBeUndefined();
      }
    }
  });

  it('finds a speed above VNE', () => {
    let settings = [setting('1', 300, null), setting('2', 100, 290), setting('3', 80, 280)];
    let warnings = settings.map((_, index) => flapWarning(settings, index, 280 / 3.6));
    expect(warnings).toEqual(['Higher than VNE', 'Higher than VNE', undefined]);
  });

  it('finds two settings with the same name', () => {
    let settings = [setting('L', 100, 280), setting('2', 90, 280), setting('l ', 100, 280)];
    let warnings = settings.map((_, index) => flapWarning(settings, index, null));
    let warning = 'Another flap setting has this name';
    expect(warnings).toEqual([warning, undefined, warning]);
  });

  it('finds two settings with the same best speed', () => {
    let settings = [setting('1', 100, 280), setting('2', 80, 280), setting('3', 100, 280)];
    let warnings = settings.map((_, index) => flapWarning(settings, index, null));
    expect(warnings).toEqual([undefined, undefined, 'Starts at the same speed as 1']);
  });
});
