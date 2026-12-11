import type { AirspaceOperatingPeriod } from '#lib/airspace.js';

import { describe, expect, it } from 'vitest';

import {
  formatAirspaceActivity,
  formatAirspaceDateTime,
  formatAirspaceDays,
  formatAirspaceType,
  formatLimitConversion,
  formatOfficialLimit,
  formatOperatingTime,
  groupOperatingPeriods,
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

it('formats types and activities for the selected locale', () => {
  expect(formatAirspaceType(4, 'en')).toBe('Control zone');
  expect(formatAirspaceType(4, 'de')).toBe('Kontrollzone');
  expect(formatAirspaceActivity(5, 'en')).toBe('Hang gliding or paragliding');
});

describe('formatAirspaceDays', () => {
  it('formats consecutive days as a range', () => {
    expect(formatAirspaceDays([0, 1, 2, 3, 4], 'en')).toBe('Mon–Fri');
    expect(formatAirspaceDays([0, 1, 2, 3, 4], 'de')).toBe('Mo–Fr');
    expect(formatAirspaceDays([0, 1, 2, 3, 4, 5, 6], 'en')).toBe('Mon–Sun');
  });

  it('lists separate days', () => {
    expect(formatAirspaceDays([5], 'en')).toBe('Sat');
    expect(formatAirspaceDays([0, 1, 2, 4], 'en')).toBe('Mon–Wed, Fri');
    expect(formatAirspaceDays([0, 6], 'en')).toBe('Mon, Sun');
  });
});

describe('groupOperatingPeriods', () => {
  let period = {
    byNotam: false,
    dayOfWeek: 0,
    publicHolidaysExcluded: false,
    startTime: '07:00',
    endTime: '16:00',
    sunrise: false,
    sunset: false,
  };

  /** Groups the periods and returns the days and the time of each group. */
  function group(...periods: Partial<AirspaceOperatingPeriod>[]) {
    let groups = groupOperatingPeriods(periods.map((values) => ({ ...period, ...values })));
    return groups.map(({ days, period }) => [days, formatOperatingTime(period)]);
  }

  it('groups days that differ only in the day', () => {
    expect(group({}, { dayOfWeek: 1 }, { dayOfWeek: 3 })).toEqual([[[0, 1, 3], '07:00–16:00']]);
  });

  it('ignores zero seconds', () => {
    expect(group({}, { dayOfWeek: 1, startTime: '07:00:00' })).toEqual([[[0, 1], '07:00–16:00']]);
  });

  it.each<[string, Partial<AirspaceOperatingPeriod>]>([
    ['time', { startTime: '08:00' }],
    ['sunset', { endTime: undefined, sunset: true }],
    ['absent time', { startTime: undefined, endTime: undefined }],
    ['public holidays', { publicHolidaysExcluded: true }],
    ['NOTAM flag', { byNotam: true }],
    ['remarks', { remarks: 'GLIDING ONLY' }],
  ])('separates days with a different %s', (_, values) => {
    let groups = group({}, { ...values, dayOfWeek: 1 }, { dayOfWeek: 2 });

    expect(groups.map(([days]) => days)).toEqual([[0, 2], [1]]);
  });

  it('groups each of several periods on one day', () => {
    let morning = { endTime: '12:00' };
    let afternoon = { startTime: '13:00' };

    expect(
      group(morning, afternoon, { ...morning, dayOfWeek: 1 }, { ...afternoon, dayOfWeek: 1 }),
    ).toEqual([
      [[0, 1], '07:00–12:00'],
      [[0, 1], '13:00–16:00'],
    ]);
  });

  it('merges equal periods on one day', () => {
    expect(group({}, {})).toEqual([[[0], '07:00–16:00']]);
  });

  it('sorts the groups by day', () => {
    let weekend = { startTime: '09:00' };

    expect(
      group({ ...weekend, dayOfWeek: 6 }, {}, { ...weekend, dayOfWeek: 5 }, { dayOfWeek: 1 }),
    ).toEqual([
      [[0, 1], '07:00–16:00'],
      [[5, 6], '09:00–16:00'],
    ]);
  });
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
