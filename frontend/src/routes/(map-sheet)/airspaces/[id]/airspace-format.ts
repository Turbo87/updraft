import type { Locale } from '#lib/protocol/generated/Locale.js';

import { m } from '#lib/paraglide/messages.js';

export function formatAirspaceDateTime(value: string, locale: Locale): string {
  return new Intl.DateTimeFormat(locale, {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: 'UTC',
  }).format(new Date(value));
}

export function formatAirspaceTime(value: string): string {
  return value.endsWith(':00') ? value.slice(0, -3) : value;
}

export function formatAirspaceDay(dayOfWeek: number, locale: Locale): string {
  let date = new Date(Date.UTC(1970, 0, 5 + dayOfWeek));
  return new Intl.DateTimeFormat(locale, { weekday: 'long', timeZone: 'UTC' }).format(date);
}

export function formatAirspaceType(type: number, locale: Locale): string {
  return m.airspace_type_value({ type }, { locale });
}

export function formatAirspaceClass(icaoClass: number, locale: Locale): string {
  return m.icao_class_value({ icaoClass }, { locale });
}

export function formatAirspaceActivity(activity: number, locale: Locale): string {
  return m.airspace_activity_value({ activity }, { locale });
}
