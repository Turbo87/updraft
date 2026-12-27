import { describe, expect, it } from 'vitest';

import {
  nearestSteps,
  withBearing,
  withOuterLimit,
  withoutOuterLimit,
  zoneOfType,
  zoneType,
} from './zone-types';
import { DAEC_KEYHOLE, RACING_ZONES, zoneFixture } from './zones.fixture';

const LINE = zoneFixture({ r1Meters: 1_000, line: true });
const SECTOR = zoneFixture({ r1Meters: 20_000, a1Degrees: 45 });
const OPEN_KEYHOLE = { ...DAEC_KEYHOLE, r1Meters: null };

describe('zoneType()', () => {
  it('finds the type from the values', () => {
    for (let isArea of [false, true]) {
      expect(zoneType(LINE, { isArea })).toBe('line');
      expect(zoneType(zoneFixture(), { isArea })).toBe('cylinder');
      let filled = zoneFixture({ r2Meters: 200, a2Degrees: 180 });
      expect(zoneType(filled, { isArea })).toBe('cylinder');
      let ring = zoneFixture({ r1Meters: 10_000, r2Meters: 500 });
      expect(zoneType(ring, { isArea })).toBe('custom');
    }
  });

  it('counts only a sector of 90° from the legs with a cylinder as a keyhole', () => {
    let type = (values = {}) => zoneType({ ...DAEC_KEYHOLE, ...values }, { isArea: false });
    expect(type()).toBe('keyhole');
    expect(type({ r1Meters: null, r2Meters: 1_000 })).toBe('keyhole');
    expect(type({ a1Degrees: 60 })).toBe('custom');
    expect(type({ style: 'fixed' })).toBe('custom');
    expect(type({ r2Meters: 0 })).toBe('custom');
    expect(type({ a2Degrees: 90 })).toBe('custom');
  });

  it('counts a limited sector without an inner part as a sector only in an area', () => {
    let fixed = { ...SECTOR, a1Degrees: 30, style: 'fixed' } as const;
    expect(zoneType(SECTOR, { isArea: true })).toBe('sector');
    expect(zoneType(fixed, { isArea: true })).toBe('sector');
    expect(zoneType(SECTOR, { isArea: false })).toBe('custom');
    expect(zoneType({ ...SECTOR, r1Meters: null }, { isArea: true })).toBe('custom');
    expect(zoneType(DAEC_KEYHOLE, { isArea: true })).toBe('custom');
  });
});

describe('zoneOfType()', () => {
  it('starts with the zone of the rules when it has the type', () => {
    let { start, turnpoint, finish } = RACING_ZONES;
    let small = zoneFixture();
    let options = { isArea: false };
    expect(zoneOfType('line', small, { ...options, ruleZone: start })).toEqual(start);
    expect(zoneOfType('keyhole', small, { ...options, ruleZone: turnpoint })).toEqual(turnpoint);
    expect(zoneOfType('cylinder', LINE, { ...options, ruleZone: finish })).toEqual(finish);
    let open = { ...options, ruleZone: OPEN_KEYHOLE };
    expect(zoneOfType('keyhole', small, open)).toEqual(OPEN_KEYHOLE);
  });

  it('starts with a usual zone when the rules have another type', () => {
    let start = (type: 'cylinder' | 'line' | 'keyhole', ruleZone = LINE) =>
      zoneOfType(type, SECTOR, { ruleZone, isArea: false });
    expect(start('cylinder')).toEqual(zoneFixture());
    expect(start('keyhole')).toEqual(DAEC_KEYHOLE);
    expect(start('line', DAEC_KEYHOLE)).toEqual(zoneFixture({ r1Meters: 500, line: true }));
  });

  it('keeps the radius between a cylinder and a sector in an area', () => {
    let options = { ruleZone: zoneFixture({ r1Meters: 20_000 }), isArea: true };
    let cylinder = zoneFixture({ r1Meters: 30_000 });
    let sector = zoneOfType('sector', cylinder, options);
    expect(sector).toEqual({ ...SECTOR, r1Meters: 30_000 });
    expect(zoneOfType('cylinder', sector, options)).toEqual(cylinder);
    expect(zoneOfType('cylinder', LINE, options).r1Meters).toBe(20_000);
    expect(zoneOfType('sector', OPEN_KEYHOLE, options).r1Meters).toBe(20_000);
  });

  it('keeps a zone that has the type already, and each zone except a line as a custom zone', () => {
    let options = { ruleZone: DAEC_KEYHOLE, isArea: false };
    let cylinder = zoneFixture({ r1Meters: 7_000 });
    expect(zoneOfType('cylinder', cylinder, options)).toBe(cylinder);
    expect(zoneOfType('custom', cylinder, options)).toBe(cylinder);
    expect(zoneOfType('custom', LINE, options)).toEqual(DAEC_KEYHOLE);
  });
});

describe('withoutOuterLimit() and withOuterLimit()', () => {
  it('removes and adds the outer radius', () => {
    expect(withoutOuterLimit(DAEC_KEYHOLE)).toEqual(OPEN_KEYHOLE);
    expect(withOuterLimit(OPEN_KEYHOLE)).toEqual(DAEC_KEYHOLE);
  });

  it('makes only zones that the core accepts', () => {
    // A full circle without a limit would be the whole Earth.
    expect(withoutOuterLimit(zoneFixture())).toMatchObject({ r1Meters: null, a1Degrees: 45 });
    let large = { ...OPEN_KEYHOLE, r2Meters: 50_000 };
    expect(withOuterLimit(large).r1Meters).toBe(100_000);
  });
});

describe('withBearing()', () => {
  it('stores the opposite direction as in a CUP file', () => {
    let a12 = (bearing: number) => withBearing(SECTOR, bearing).a12Degrees;
    expect(withBearing(SECTOR, 30)).toEqual({ ...SECTOR, style: 'fixed', a12Degrees: 210 });
    expect([0, 180, 270, 360, -90].map(a12)).toEqual([180, 0, 90, 180, 90]);
  });
});

describe('nearestSteps()', () => {
  it('returns the next lower and the next higher step', () => {
    expect(nearestSteps(2, [1, 2, 3])).toEqual({ less: 1, more: 3 });
    expect(nearestSteps(2.5, [1, 2, 3])).toEqual({ less: 2, more: 3 });
    expect(nearestSteps(1, [1, 2, 3])).toEqual({ less: undefined, more: 2 });
    expect(nearestSteps(4, [1, 2, 3])).toEqual({ less: 3, more: undefined });
  });
});
