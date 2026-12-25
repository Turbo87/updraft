import type { TrafficAltitudeSample } from '#lib/map/traffic-trail.js';

/**
 * Returns the altitudes of the last minutes of a flight, up to 10, with one altitude per second until
 * the time `end` in milliseconds. In the 10 minutes, a climb is between two glides.
 */
export function altitudesFixture(
  minutes: number,
  { baseMeters = 1000, end = 0 } = {},
): TrafficAltitudeSample[] {
  let count = minutes * 60;
  return Array.from({ length: count + 1 }, (_, index) => {
    let phase = 1 - (count - index) / 600;
    let climb = Math.min(Math.max((phase - 0.2) / 0.4, 0), 1) * 420;
    // A thermal is stronger on one side of each circle.
    let circle = 5 * Math.sin((2 * Math.PI * index) / 25);
    return {
      milliseconds: end + (index - count) * 1000,
      altitudeMeters: baseMeters + climb - phase * 250 + circle,
      sourceChanges: 0,
    };
  });
}
