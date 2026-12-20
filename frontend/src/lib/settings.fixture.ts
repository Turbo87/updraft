import type { Settings } from '#lib/protocol/generated/Settings.js';
import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

export const metricUnits: UnitSettings = {
  altitude: 'm',
  distance: 'km',
  speed: 'km/h',
  verticalSpeed: 'm/s',
  mass: 'kg',
  wingLoading: 'kg/m²',
  volume: 'L',
  centerOfGravity: 'mm',
};

export function settingsFixture(overrides: Partial<Settings> = {}): Settings {
  return {
    locale: null,
    arrivalReserve: 200,
    climbAverageMethod: 'smoothed20s',
    hillshadeDirection: 'fixed',
    trailColorMode: 'relativeVario',
    trailLength: 60,
    trailDriftCompensation: false,
    relativeAltitudeDistance: 10_000,
    trafficTrailMode: 'vario',
    ognTraffic: true,
    ownshipDeadReckoning: true,
    satelliteBackgroundLoading: true,
    debugRecording: false,
    energyCompensation: true,
    flarmPositionCorrection: true,
    ...overrides,
    units: { ...metricUnits, ...overrides.units },
  };
}
