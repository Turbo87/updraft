import type { AirspaceLimit, AirspaceOperatingPeriod } from '#lib/airspace.js';
import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
import type { Locale } from '#lib/protocol/generated/Locale.js';

import { flightLevelAltitude, formatAirspaceLimit } from '#lib/airspace.js';
import { m } from '#lib/paraglide/messages.js';
import { convertAltitude } from '#lib/units.js';

export function formatAirspaceDateTime(value: string, locale: Locale): string {
  return new Intl.DateTimeFormat(locale, {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: 'UTC',
  }).format(new Date(value));
}

/**
 * Formats the start and the end time of an operating period, such as
 * `08:30–Sunset`. An absent time stays open, as in `08:30–`. Returns `null`
 * without both times.
 */
export function formatOperatingTime(period: AirspaceOperatingPeriod): string | null {
  let start = period.sunrise ? m.sunrise_value() : formatTime(period.startTime);
  let end = period.sunset ? m.sunset_value() : formatTime(period.endTime);
  return start || end ? `${start}–${end}` : null;
}

function formatTime(value = ''): string {
  return value.replace(/^(\d+:\d+):00$/, '$1');
}

export function formatAirspaceDay(dayOfWeek: number, locale: Locale): string {
  let date = new Date(Date.UTC(1970, 0, 5 + dayOfWeek));
  return new Intl.DateTimeFormat(locale, { weekday: 'long', timeZone: 'UTC' }).format(date);
}

export function formatAirspaceType(type: number, locale: Locale): string {
  return m.airspace_type_value({ type }, { locale });
}

export function formatAirspaceActivity(activity: number, locale: Locale): string {
  return m.airspace_activity_value({ activity }, { locale });
}

/** Formats an airspace limit in the unit that the source publishes. */
export function formatOfficialLimit(limit: AirspaceLimit): string {
  return formatAirspaceLimit(limit, 'unit' in limit && limit.unit === 0 ? 'm' : 'ft');
}

/**
 * Formats an airspace limit in the display unit, or returns `null` if the
 * official form already shows it.
 *
 * A flight level shows its approximate MSL altitude for the QNH in hPa.
 */
export function formatLimitConversion(
  limit: AirspaceLimit,
  altitudeUnit: AltitudeUnit,
  qnh: number,
): string | null {
  if ('unit' in limit && limit.unit === 6) {
    let altitude = convertAltitude(flightLevelAltitude(limit.value, qnh), altitudeUnit);
    return `≈ ${Math.round(altitude)} ${altitudeUnit} (QNH ${qnh})`;
  }

  let converted = formatAirspaceLimit(limit, altitudeUnit);
  return converted === formatOfficialLimit(limit) ? null : converted;
}
