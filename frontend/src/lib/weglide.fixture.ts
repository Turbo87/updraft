import type {
  WeglideFlight,
  WeglideFlightTrack,
  WeglideGlider,
  WeglidePilot,
  WeglideTrackPoint,
} from './client/index';

/** A drawing, because tests and stories must not show a real pilot. */
const DRAWN_PORTRAIT = `data:image/svg+xml,${encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 88 88"><path fill="#7dd3fc" d="M0 0h88v88H0z"/><path fill="#b91c1c" d="M14 88c2-19 14-26 30-26s28 7 30 26z"/><circle cx="44" cy="42" r="17" fill="#f1c6a5"/><path fill="#f8fafc" d="M20 41c4-32 44-32 48 0-14-3-34-3-48 0z"/></svg>',
)}`;

export function weglideFlight(overrides: Partial<WeglideFlight> = {}): WeglideFlight {
  return {
    takeoffUnixMilliseconds: Date.UTC(2026, 6, 4, 9, 42),
    airfield: 'Unterwössen',
    distanceMeters: 268_100,
    averageSpeedMetersPerSecond: 25,
    ...overrides,
  };
}

export function weglidePilot(overrides: Partial<WeglidePilot> = {}): WeglidePilot {
  return { name: 'Lena Vogt', picture: DRAWN_PORTRAIT, ...overrides };
}

export function weglideGlider(overrides: Partial<WeglideGlider> = {}): WeglideGlider {
  return { flight: weglideFlight(), pilot: weglidePilot(), ...overrides };
}

/** Returns a point at 50° north and 6° east that moves north by 0.001 degrees per second. */
export function weglideTrackPoint(seconds: number, altitudeMslMeters = 1000): WeglideTrackPoint {
  return {
    unixMilliseconds: seconds * 1000,
    position: { latitudeDegrees: 50 + seconds / 1000, longitudeDegrees: 6 },
    altitudeMslMeters,
  };
}

/** Returns a climb of 2 m/s for 100 seconds, which ended 1 minute ago. */
export function weglideFlightTrack(
  overrides: Partial<WeglideFlightTrack> = {},
): WeglideFlightTrack {
  return {
    serverUnixMilliseconds: 160_000,
    parts: [[weglideTrackPoint(0), weglideTrackPoint(100, 1200)]],
    ...overrides,
  };
}
