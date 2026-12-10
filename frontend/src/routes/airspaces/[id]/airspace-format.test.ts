import { expect, it } from 'vitest';

import {
  formatAirspaceActivity,
  formatAirspaceClass,
  formatAirspaceDateTime,
  formatAirspaceDay,
  formatAirspaceTime,
  formatAirspaceType,
} from './airspace-format';

it('formats airspace dates for the selected locale', () => {
  expect(formatAirspaceDateTime('2026-04-12T08:30:00Z', 'en')).toBe('Apr 12, 2026, 8:30 AM');
  expect(formatAirspaceDateTime('2026-04-12T08:30:00Z', 'de')).toBe('12.04.2026, 08:30');
});

it('omits zero seconds from operating times', () => {
  expect(formatAirspaceTime('08:30:00')).toBe('08:30');
  expect(formatAirspaceTime('08:30:15')).toBe('08:30:15');
});

it('formats classifications and operating days for the selected locale', () => {
  expect(formatAirspaceType(4, 'en')).toBe('Control zone');
  expect(formatAirspaceType(4, 'de')).toBe('Kontrollzone');
  expect(formatAirspaceClass(3, 'en')).toBe('Class D');
  expect(formatAirspaceClass(8, 'de')).toBe('Nicht klassifiziert');
  expect(formatAirspaceActivity(5, 'en')).toBe('Hang gliding or paragliding');
  expect(formatAirspaceDay(6, 'de')).toBe('Sonntag');
});
