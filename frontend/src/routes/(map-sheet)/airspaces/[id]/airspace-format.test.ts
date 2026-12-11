import { describe, expect, it } from 'vitest';

import {
  formatAirspaceActivity,
  formatAirspaceDateTime,
  formatAirspaceDay,
  formatAirspaceType,
  formatLimitConversion,
  formatOfficialLimit,
  formatOperatingTime,
} from './airspace-format';

it('formats airspace dates for the selected locale', () => {
  expect(formatAirspaceDateTime('2026-04-12T08:30:00Z', 'en')).toBe('Apr 12, 2026, 8:30 AM');
  expect(formatAirspaceDateTime('2026-04-12T08:30:00Z', 'de')).toBe('12.04.2026, 08:30');
});

describe('formatOperatingTime', () => {
  let period = {
    byNotam: false,
    dayOfWeek: 0,
    publicHolidaysExcluded: false,
    sunrise: false,
    sunset: false,
  };

  it('omits zero seconds', () => {
    expect(formatOperatingTime({ ...period, startTime: '08:30:00', endTime: '17:00:15' })).toBe(
      '08:30–17:00:15',
    );
  });

  it('names the sunrise and the sunset', () => {
    expect(formatOperatingTime({ ...period, sunrise: true, sunset: true })).toBe('Sunrise–Sunset');
  });

  it('leaves an absent time open', () => {
    expect(formatOperatingTime({ ...period, startTime: '08:30' })).toBe('08:30–');
    expect(formatOperatingTime({ ...period, endTime: '17:00' })).toBe('–17:00');
    expect(formatOperatingTime(period)).toBeNull();
  });
});

it('formats types, activities, and operating days for the selected locale', () => {
  expect(formatAirspaceType(4, 'en')).toBe('Control zone');
  expect(formatAirspaceType(4, 'de')).toBe('Kontrollzone');
  expect(formatAirspaceActivity(5, 'en')).toBe('Hang gliding or paragliding');
  expect(formatAirspaceDay(6, 'de')).toBe('Sonntag');
});

it('formats limits in their official unit', () => {
  expect(formatOfficialLimit({ referenceDatum: 1, unit: 1, value: 5000 })).toBe('5000 ft');
  expect(formatOfficialLimit({ referenceDatum: 0, unit: 1, value: 500 })).toBe('500 ft AGL');
  expect(formatOfficialLimit({ referenceDatum: 1, unit: 0, value: 1350 })).toBe('1350 m');
  expect(formatOfficialLimit({ referenceDatum: 2, unit: 6, value: 65 })).toBe('FL 65');
  expect(formatOfficialLimit({ referenceDatum: 0, unit: 0, value: 0 })).toBe('GND');
  expect(formatOfficialLimit({ unlimited: true })).toBe('UNL');
});

describe('formatLimitConversion', () => {
  it('converts a limit to a different display unit', () => {
    let limit = { referenceDatum: 1 as const, unit: 1 as const, value: 5000 };

    expect(formatLimitConversion(limit, 'm', 1008)).toBe('1524 m');
    expect(formatLimitConversion(limit, 'ft', 1008)).toBeNull();
  });

  it('shows no MSL height for an AGL limit', () => {
    let limit = { referenceDatum: 0 as const, unit: 1 as const, value: 500 };

    expect(formatLimitConversion(limit, 'm', 1008)).toBe('152 m AGL');
  });

  it('shows the MSL height of a flight level with the QNH', () => {
    let limit = { referenceDatum: 2 as const, unit: 6 as const, value: 65 };

    expect(formatLimitConversion(limit, 'm', 1008)).toBe('≈ 1937 m (QNH 1008)');
    expect(formatLimitConversion(limit, 'ft', 1008)).toBe('≈ 6356 ft (QNH 1008)');
    expect(formatLimitConversion(limit, 'ft', 1013.25)).toBe('≈ 6500 ft (QNH 1013.25)');
  });

  it('shows nothing for a limit without a unit', () => {
    expect(formatLimitConversion({ referenceDatum: 0, unit: 0, value: 0 }, 'ft', 1008)).toBeNull();
    expect(formatLimitConversion({ unlimited: true }, 'm', 1008)).toBeNull();
  });
});
