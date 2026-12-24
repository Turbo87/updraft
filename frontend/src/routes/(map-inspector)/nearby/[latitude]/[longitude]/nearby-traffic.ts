import type { Locale } from '#lib/protocol/generated/Locale.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficAlarmLevel } from '#lib/protocol/generated/TrafficAlarmLevel.js';
import type { TrafficType } from '#lib/protocol/generated/TrafficType.js';

import { m } from '#lib/paraglide/messages.js';
import { formatTrafficId } from '#lib/traffic-id.js';

/**
 * Names a traffic target by its competition ID and its registration.
 *
 * Without both, the name is the formatted traffic ID.
 */
export function formatTrafficName(id: string, target: PublishedTrafficTarget): string {
  let { competitionId, registration } = target.identity;
  return [competitionId, registration].filter(Boolean).join(' · ') || formatTrafficId(id);
}

/**
 * Lists the names that a traffic target has besides its competition ID, the most important first.
 *
 * These are the pilot, the aircraft model, and the registration. Without a competition ID, the
 * registration is not in the list, because it takes the place of the competition ID.
 *
 * Without a pilot and an aircraft model, the list starts with the aircraft type. The formatted
 * traffic ID follows if the list has no registration.
 */
export function trafficNames(target: PublishedTrafficTarget, locale: Locale): string[] {
  let { competitionId, registration, pilot, aircraftModel } = target.identity;
  let otherRegistration = competitionId ? registration : undefined;
  if (!pilot && !aircraftModel) {
    let { id, trafficType } = target;
    let type = formatTrafficType(trafficType, locale);
    let title = trafficType === 'unknown' ? m.unknown_aircraft({}, { locale }) : type;
    return [title, otherRegistration ?? formatTrafficId(id)];
  }
  return [pilot, aircraftModel, otherRegistration].filter((name) => name !== undefined);
}

export function formatTrafficType(trafficType: TrafficType, locale: Locale): string {
  return m.traffic_type_value({ trafficType }, { locale });
}

export function formatTrafficAlarmLevel(alarmLevel: TrafficAlarmLevel, locale: Locale): string {
  return m.traffic_alarm_level_value({ alarmLevel }, { locale });
}
