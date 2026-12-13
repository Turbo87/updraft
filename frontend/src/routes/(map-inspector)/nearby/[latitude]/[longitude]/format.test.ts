import { describe, expect, it } from 'vitest';

import { formatArrivalHeight, formatInspectorDistance } from './format';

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

describe('formatInspectorDistance()', () => {
  it.each([
    [0, 'km', '0.0'],
    [9_940, 'km', '9.9'],
    [9_960, 'km', '10'],
    [12_400, 'km', '12'],
    [152_600, 'km', '153'],
    [18_520, 'nm', '10'],
    [12_400, 'nm', '6.7'],
  ] as const)('formats %d m in %s as %s', (meters, unit, expected) => {
    expect(formatInspectorDistance(meters, unit)).toBe(expected);
  });
});
