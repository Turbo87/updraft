import { describe, expect, it } from 'vitest';

import { handicapsSummary } from './configuration-label.js';

describe('handicapsSummary()', () => {
  it.each([
    [108, 107.5, 'DMSt 108, OLC 107.5'],
    [108, null, 'DMSt 108'],
    [null, 108, 'OLC 108'],
    [null, null, 'Not set'],
  ])('names the known values of DMSt %s and OLC %s', (dmstIndex, olcHandicap, summary) => {
    expect(handicapsSummary({ dmstIndex, olcHandicap })).toBe(summary);
  });
});
