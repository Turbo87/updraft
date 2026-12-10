import type { Settings } from '#lib/protocol/generated/Settings.js';

export function defaultSettings(): Settings {
  return {
    locale: null,
    polar: 'LS 8',
    arrivalReserve: 200,
    climbAverageMethod: 'smoothed20s',
    energyCompensation: true,
    flarmPositionCorrection: true,
    hillshadeDirection: 'fixed',
    trailColorMode: 'relativeVario',
    trailLength: 60,
    trailDriftCompensation: false,
    ownshipDeadReckoning: true,
    debugRecording: false,
    units: { altitude: 'm', distance: 'km', speed: 'km/h', verticalSpeed: 'm/s' },
  };
}
