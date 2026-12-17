import { describe, expect, it } from 'vitest';

import { metricUnits } from '#lib/settings.fixture.js';
import { handicapsSummary, massesSummary } from './configuration-label.js';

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

describe('massesSummary()', () => {
  it.each([
    [262.5, 525, 'Empty 262.5 kg, max. 525 kg'],
    [262.5, null, 'Empty 262.5 kg'],
    [null, 525, 'No empty mass, max. 525 kg'],
    [null, null, 'No empty mass'],
  ])('names the known masses of %s and %s', (emptyMass, maxTakeoffMass, summary) => {
    let text = massesSummary({ emptyMass, maxTakeoffMass }, metricUnits);
    expect(text.replaceAll('\u00a0', ' ')).toBe(summary);
  });
});
