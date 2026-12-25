import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';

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
