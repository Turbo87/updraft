import { describe, expect, it } from 'vitest';

import { formatAirspaceLimit } from './airspace';

describe('formatAirspaceLimit', () => {
  it('formats special limits', () => {
    expect(formatAirspaceLimit({ referenceDatum: 0, unit: 0, value: 0 }, 'ft')).toBe('GND');
    expect(formatAirspaceLimit({ referenceDatum: 2, unit: 6, value: 120 }, 'ft')).toBe('FL 120');
    expect(formatAirspaceLimit({ unlimited: true }, 'ft')).toBe('UNL');
  });

  it('converts limits to the configured altitude unit', () => {
    let limit = { referenceDatum: 0 as const, unit: 1 as const, value: 500 };

    expect(formatAirspaceLimit(limit, 'ft')).toBe('500 ft AGL');
    expect(formatAirspaceLimit(limit, 'm')).toBe('152 m AGL');
    expect(formatAirspaceLimit({ ...limit, referenceDatum: 1 }, 'm')).toBe('152 m MSL');
  });
});
