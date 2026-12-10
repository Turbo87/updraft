import { expect, it } from 'vitest';

import { formatTrafficAlarmLevel, formatTrafficId, formatTrafficType } from './nearby-traffic';

it('formats a canonical traffic ID for display', () => {
  expect(formatTrafficId('flarm:ABC123')).toBe('FLARM ABC123');
  expect(formatTrafficId('unknown')).toBe('unknown');
});

it('formats a traffic type for the selected locale', () => {
  expect(formatTrafficType('towPlane', 'en')).toBe('Tow plane');
  expect(formatTrafficType('towPlane', 'de')).toBe('Schleppflugzeug');
});

it('formats a traffic alarm level for the selected locale', () => {
  expect(formatTrafficAlarmLevel('important', 'en')).toBe('Important');
  expect(formatTrafficAlarmLevel('important', 'de')).toBe('Wichtig');
});
