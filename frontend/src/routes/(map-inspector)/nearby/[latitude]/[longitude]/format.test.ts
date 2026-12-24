import { describe, expect, it } from 'vitest';

import { formatArrivalHeight } from './format';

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
