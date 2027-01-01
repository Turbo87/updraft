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

export function defaultSettings(): Settings {
  return {
    locale: null,
    arrivalReserve: 200,
    timeReserve: 8,
    climbAverageMethod: 'smoothed20s',
    energyCompensation: true,
    automaticMacCready: true,
    flarmPositionCorrection: true,
    hillshadeDirection: 'fixed',
    trailColorMode: 'relativeVario',
    trailLength: 60,
    trailDriftCompensation: false,
    relativeAltitudeDistance: 10_000,
    trafficTrailMode: 'vario',
    ognTraffic: true,
    ownshipDeadReckoning: true,
    distanceCircles: true,
    weatherBackgroundLoading: true,
    developerMode: false,
    debugPanel: false,
    tileBoundaries: false,
    hitAreas: false,
    collisionBoxes: false,
    mapPadding: false,
    overdraw: false,
    continuousRedraw: false,
    debugRecording: false,
    audioVario: false,
    microphoneEngineNoise: true,
    units: { ...metricUnits },
  };
}
