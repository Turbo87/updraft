import type { Locale } from '#lib/protocol/generated/Locale.js';
import type { TrafficAlarmLevel } from '#lib/protocol/generated/TrafficAlarmLevel.js';
import type { TrafficType } from '#lib/protocol/generated/TrafficType.js';

import { m } from '#lib/paraglide/messages.js';

export function formatTrafficId(id: string): string {
  let separator = id.indexOf(':');
  return separator === -1
    ? id
    : `${id.slice(0, separator).toUpperCase()} ${id.slice(separator + 1)}`;
}

export function formatTrafficType(trafficType: TrafficType, locale: Locale): string {
  return m.traffic_type_value({ trafficType }, { locale });
}

export function formatTrafficAlarmLevel(alarmLevel: TrafficAlarmLevel, locale: Locale): string {
  return m.traffic_alarm_level_value({ alarmLevel }, { locale });
}
