import { describe, expect, it } from 'vitest';

import { trafficTarget } from '#lib/traffic.fixture.js';
import { formatTrafficAlarmLevel, formatTrafficName, formatTrafficType } from './nearby-traffic';

it('formats a traffic type for the selected locale', () => {
  expect(formatTrafficType('towPlane', 'en')).toBe('Tow plane');
  expect(formatTrafficType('towPlane', 'de')).toBe('Schleppflugzeug');
});

it('formats a traffic alarm level for the selected locale', () => {
  expect(formatTrafficAlarmLevel('important', 'en')).toBe('Important');
  expect(formatTrafficAlarmLevel('important', 'de')).toBe('Wichtig');
});

describe('formatTrafficName()', () => {
  it.each([
    [{ competitionId: 'EL', registration: 'D-1234' }, 'EL · D-1234'],
    [{ competitionId: 'EL' }, 'EL'],
    [{ registration: 'D-1234' }, 'D-1234'],
    [{ pilot: 'Jane Doe' }, 'RANDOM ABC123'],
  ])('names a target with the identity %o', (identity, expected) => {
    let id = 'random:ABC123';
    expect(formatTrafficName(id, trafficTarget(id, { identity }))).toBe(expected);
  });

  it('shows the traffic ID without a target', () => {
    expect(formatTrafficName('ABC123', null)).toBe('ABC123');
  });
});
