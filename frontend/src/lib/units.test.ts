import { afterEach, describe, expect, it } from 'vitest';

import { applyLocaleSetting } from './i18n.svelte.js';
import {
  convertAltitude,
  convertDistance,
  convertSpeed,
  convertVerticalSpeed,
  formatArrivalHeight,
  formatBearing,
  formatDistance,
} from './units.js';

describe('convertAltitude', () => {
  it('converts canonical meters to the selected altitude unit', () => {
    expect(convertAltitude(1_000, 'm')).toBe(1_000);
    expect(convertAltitude(1_000, 'ft')).toBeCloseTo(3_280.84);
  });
});

describe('convertDistance', () => {
  it('converts canonical meters to metric, imperial, and aviation units', () => {
    expect(convertDistance(18_520, 'km')).toBeCloseTo(18.52);
    expect(convertDistance(18_520, 'mi')).toBeCloseTo(11.508);
    expect(convertDistance(18_520, 'nm')).toBe(10);
  });
});

describe('convertSpeed', () => {
  it('converts canonical meters per second to metric, imperial, and aviation units', () => {
    expect(convertSpeed(10, 'km/h')).toBe(36);
    expect(convertSpeed(10, 'mph')).toBeCloseTo(22.369);
    expect(convertSpeed(10, 'kt')).toBeCloseTo(19.438);
  });
});

describe('convertVerticalSpeed', () => {
  it('converts canonical meters per second to the selected vertical speed unit', () => {
    expect(convertVerticalSpeed(1, 'm/s')).toBe(1);
    expect(convertVerticalSpeed(1, 'ft/min')).toBeCloseTo(196.85);
    expect(convertVerticalSpeed(1, 'kt')).toBeCloseTo(1.944);
  });
});

describe('formatArrivalHeight()', () => {
  it.each([
    [410.4, 'm', '+410'],
    [0, 'm', '+0'],
    [-0.4, 'm', '+0'],
    [-120.6, 'm', '−121'],
    [100, 'ft', '+328'],
  ] as const)('formats %d in %s as %s', (meters, unit, expected) => {
    expect(formatArrivalHeight(meters, unit)).toBe(expected);
  });
});

describe('formatDistance()', () => {
  afterEach(() => applyLocaleSetting('en'));

  it.each([
    [0, 'km', '0.0'],
    [9_949, 'km', '9.9'],
    [9_950, 'km', '10'],
    [12_400, 'km', '12'],
    [152_600, 'km', '153'],
    [1_130_000, 'km', '1130'],
    [18_520, 'nm', '10'],
    [12_400, 'nm', '6.7'],
  ] as const)('formats %d m in %s as %s', (meters, unit, expected) => {
    expect(formatDistance(meters, unit)).toBe(expected);
  });

  it('uses the decimal comma of the language', () => {
    applyLocaleSetting('de');
    expect(formatDistance(8_400, 'km')).toBe('8,4');
  });
});

describe('formatBearing()', () => {
  it.each([
    [44.6, '045°'],
    [359.4, '359°'],
    [359.6, '000°'],
  ])('formats %d as %s', (degrees, expected) => {
    expect(formatBearing(degrees)).toBe(expected);
  });
});
