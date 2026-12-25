import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficRecord } from '#lib/protocol/generated/TrafficRecord.js';

export function trafficRecord(overrides: Partial<TrafficRecord>): TrafficRecord {
  return { buddyColor: null, lastBuddyColor: null, ...overrides };
}

export function trafficTarget(
  id: string,
  overrides: Partial<PublishedTrafficTarget> = {},
): PublishedTrafficTarget {
  return {
    id,
    identity: {},
    source: 'direct',
    position: { latitudeDegrees: 50.823, longitudeDegrees: 6.186 },
    altitudeMslMeters: 200,
    altitudeSourceChanges: 0,
    trafficType: 'glider',
    trackDegrees: 270,
    groundSpeedMetersPerSecond: null,
    alarmLevel: 'none',
    stale: false,
    old: false,
    positionAgeSeconds: 0,
    positionTimeMilliseconds: 0,
    ...overrides,
  };
}
