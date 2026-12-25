import type { EnteredValues } from '#lib/protocol/generated/EnteredValues.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficRecord } from '#lib/protocol/generated/TrafficRecord.js';

export function enteredValues(overrides: Partial<EnteredValues> = {}): EnteredValues {
  return {
    competitionId: null,
    registration: null,
    pilot: null,
    aircraftModel: null,
    frequency: null,
    note: null,
    ...overrides,
  };
}

export function trafficRecord({
  entered,
  ...overrides
}: Partial<Omit<TrafficRecord, 'entered'>> & {
  entered?: Partial<EnteredValues>;
} = {}): TrafficRecord {
  return {
    buddyColor: null,
    lastBuddyColor: null,
    entered: enteredValues(entered),
    ...overrides,
  };
}

export function trafficTarget(
  id: string,
  overrides: Partial<PublishedTrafficTarget> = {},
): PublishedTrafficTarget {
  return {
    id,
    identity: {},
    received: {},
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
