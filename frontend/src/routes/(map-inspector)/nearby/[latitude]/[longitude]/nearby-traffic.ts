import type { Locale } from '#lib/protocol/generated/Locale.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficAlarmLevel } from '#lib/protocol/generated/TrafficAlarmLevel.js';
import type { TrafficType } from '#lib/protocol/generated/TrafficType.js';

import { m } from '#lib/paraglide/messages.js';

export function formatTrafficId(id: string): string {
  let separator = id.indexOf(':');
  return separator === -1
    ? id
    : `${id.slice(0, separator).toUpperCase()} ${id.slice(separator + 1)}`;
}

/**
 * Names a traffic target by its callsign and its registration.
 *
 * Each field comes from the broadcast identity, else from FlarmNet. The OGN name
 * replaces a missing callsign. Without both fields, or without a target, the name
 * is the formatted traffic ID.
 */
export function formatTrafficName(id: string, target: PublishedTrafficTarget | null): string {
  let callsign =
    target?.broadcastIdentity?.callsign || target?.flarmnet?.callSign || target?.ognName;
  let registration = target?.broadcastIdentity?.registration || target?.flarmnet?.registration;
  return [callsign, registration].filter(Boolean).join(' · ') || formatTrafficId(id);
}

export function formatTrafficType(trafficType: TrafficType, locale: Locale): string {
  return m.traffic_type_value({ trafficType }, { locale });
}

export function formatTrafficAlarmLevel(alarmLevel: TrafficAlarmLevel, locale: Locale): string {
  return m.traffic_alarm_level_value({ alarmLevel }, { locale });
}
