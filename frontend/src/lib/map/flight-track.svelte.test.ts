import type { WeglideTrackPoint } from '#lib/client/index.js';
import type { FlightTrackLines } from './flight-track.svelte';
import type { TrafficPositionSample } from './traffic-trail';

import { expect, it } from 'vitest';

import { weglideTrackPoint as point } from '#lib/weglide.fixture.js';
import { routePoints } from './flight-route';
import { FlightTrack } from './flight-track.svelte';

/** The difference between the clock of WeGlide and the clock of the core in the tests. */
const CLOCK_DIFFERENCE = 5_000_000;
/** The time after which the fade of the oldest parts is complete, in seconds. */
const LONG_AGO = 1_000_000;

/** Returns a track that WeGlide sends `now` seconds after the first point. */
function trackOf(now: number, ...parts: WeglideTrackPoint[][]): FlightTrack {
  let track = { serverUnixMilliseconds: now * 1000, parts };
  return new FlightTrack(track, now * 1000 + CLOCK_DIFFERENCE);
}

function sample(seconds: number, altitudeMeters = 1000, sourceChanges = 0): TrafficPositionSample {
  let milliseconds = seconds * 1000 + CLOCK_DIFFERENCE;
  let coordinates: [number, number] = [6, 50 + seconds / 1000];
  return { milliseconds, coordinates, altitudeMeters, sourceChanges };
}

/** Returns the seconds of the points in each line, with its climb, or `gap`. */
function summary({ features }: FlightTrackLines) {
  return features.map(({ geometry, properties }) => {
    let seconds = geometry.coordinates.map(([, latitude]) => Math.round((latitude! - 50) * 1000));
    return [properties.kind === 'line' ? properties.vario : 'gap', ...seconds];
  });
}

it('joins the positions with the same climb to one line', () => {
  let track = trackOf(300, [
    point(0, 1000),
    point(50, 1110),
    point(100, 1200),
    point(150, 1160),
    point(200, 1100),
  ]);

  expect(summary(track.recordedLines)).toEqual([
    [2, 0, 50, 100],
    [-1, 100, 150, 200],
  ]);
  expect(summary(track.liveLines)).toEqual([]);
});

it('marks the gaps between the parts', () => {
  let track = trackOf(300, [point(0), point(10)], [point(100)], [point(200), point(210)]);

  expect(summary(track.recordedLines)).toEqual([
    [0, 0, 10],
    ['gap', 10, 100],
    ['gap', 100, 200],
    [0, 200, 210],
  ]);
});

it('makes the older parts paler, and glides more than climbs', () => {
  let strengths = ({ features }: FlightTrackLines) =>
    features.map(({ properties }) => 'strength' in properties && properties.strength.toFixed(2));
  let parts = [point(0, 1000), point(100, 1200), point(200, 1000)];

  expect(strengths(trackOf(200, parts).recordedLines)).toEqual(['0.99', '1.00']);
  expect(strengths(trackOf(200 + 45 * 60, parts).recordedLines)).toEqual(['0.87', '0.72']);
  expect(strengths(trackOf(LONG_AGO, parts).recordedLines)).toEqual(['0.80', '0.55']);
});

it('continues with the live positions after the last recorded one', () => {
  let track = trackOf(20, [point(0), point(10)]);
  let recorded = track.recordedLines;

  track.extend([sample(8), sample(10), sample(12), sample(14)]);
  expect(summary(track.liveLines)).toEqual([
    ['gap', 10, 12],
    [0, 12, 14],
  ]);

  track.extend([sample(12), sample(14), sample(16)]);
  expect(summary(track.liveLines)).toEqual([
    ['gap', 10, 12],
    [0, 12, 14, 16],
  ]);
  expect(track.recordedLines).toBe(recorded);
});

it('has a gap in the live positions after 20 seconds and for a new altitude source', () => {
  let track = trackOf(0, [point(0)]);
  track.extend([sample(1), sample(21), sample(42), sample(43), sample(44, 1100, 1)]);

  expect(summary(track.liveLines)).toEqual([
    ['gap', 0, 1],
    [0, 1, 21],
    ['gap', 21, 42],
    [0, 42, 43],
    ['gap', 43, 44],
  ]);
});

it('extends the route without a change of its recorded lines', () => {
  let recorded = Array.from({ length: 21 }, (_, index) => point(30 * index));
  let track = trackOf(620, recorded.slice(0, 10), recorded.slice(10));
  let { recordedRouteLines } = track;
  let length = track.route.length;
  let recordedEnd = recordedRouteLines.features.at(-1)!.geometry.coordinates.at(-1);
  expect(track.liveRouteLines.features[0]!.geometry.coordinates[0]).toEqual(recordedEnd);

  let live = [610, 700, 1100, 1110, 1115].map((seconds) => sample(seconds));
  for (let position of live) track.extend([position]);

  expect(track.recordedRouteLines).toBe(recordedRouteLines);
  expect(track.route.length).toBeGreaterThan(length);
  let positions = [
    ...recorded.map(({ unixMilliseconds }) => sample(unixMilliseconds / 1000)),
    ...live,
  ].map(({ milliseconds, coordinates }) => {
    return { milliseconds: milliseconds - CLOCK_DIFFERENCE, coordinates };
  });
  let parts = [positions.slice(0, 23), positions.slice(23)];
  expect(track.route).toEqual(routePoints(parts));
  let end = track.liveRouteLines.features.at(-1)!.geometry.coordinates.at(-1);
  expect(end).toEqual(live.at(-1)!.coordinates);
});

it('keeps the route until the next full minute', () => {
  let track = trackOf(600, [point(0), point(600)]);
  let { route } = track;

  track.extend([sample(610)]);
  expect(track.route).toBe(route);
  track.extend([sample(660)]);
  expect(track.route.at(-1)?.milliseconds).toBe(660_000);
});
