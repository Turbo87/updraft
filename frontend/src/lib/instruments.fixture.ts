import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
import type { Instruments } from '#lib/protocol/generated/Instruments.js';

export function instrumentsFixture(overrides: Partial<Instruments> = {}): Instruments {
  return {
    gps: null,
    pressureAltitude: null,
    trueAirspeed: null,
    terrainElevation: null,
    altitudeAgl: null,
    solarPosition: null,
    derived: null,
    ...overrides,
  };
}

export function gpsFixture(overrides: Partial<GpsInstruments> = {}): GpsInstruments {
  return {
    position: { latitudeDegrees: 50.823, longitudeDegrees: 6.186 },
    altitudeMeters: 1000,
    groundSpeedMetersPerSecond: 30,
    trackDegrees: 90,
    turnRateDegreesPerSecond: null,
    fixTime: null,
    stale: false,
    ...overrides,
  };
}
