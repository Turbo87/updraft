import type { Locale } from '#lib/protocol/generated/Locale.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficAlarmLevel } from '#lib/protocol/generated/TrafficAlarmLevel.js';
import type { TrafficType } from '#lib/protocol/generated/TrafficType.js';

import { m } from '#lib/paraglide/messages.js';
import { formatTrafficId } from '#lib/traffic-id.js';

/**
 * Names a traffic target by its competition ID and its registration.
 *
 * Without both, or without a target, the name is the formatted traffic ID.
 */
export function formatTrafficName(id: string, target: PublishedTrafficTarget | null): string {
  let { competitionId, registration } = target?.identity ?? {};
  return [competitionId, registration].filter(Boolean).join(' · ') || formatTrafficId(id);
}

export function formatTrafficType(trafficType: TrafficType, locale: Locale): string {
  return m.traffic_type_value({ trafficType }, { locale });
}

export function formatTrafficAlarmLevel(alarmLevel: TrafficAlarmLevel, locale: Locale): string {
  return m.traffic_alarm_level_value({ alarmLevel }, { locale });
}
