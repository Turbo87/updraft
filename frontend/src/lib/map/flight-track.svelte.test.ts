import type { WeglideFlightTrack, WeglideTrackPoint } from '#lib/client/index.js';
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
  return new FlightTrack(...response(now, parts));
}

/** Loads the track again, `now` seconds after the first point. */
function reload(track: FlightTrack, now: number, ...parts: WeglideTrackPoint[][]): void {
  track.reload(...response(now, parts));
}

function response(now: number, parts: WeglideTrackPoint[][]): [WeglideFlightTrack, number] {
  let track = { serverUnixMilliseconds: now * 1000, parts };
  return [track, now * 1000 + CLOCK_DIFFERENCE];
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

it('shows late positions after a reload and continues it with the live positions', () => {
  let track = trackOf(20, [point(0), point(10)]);
  track.extend([sample(100), sample(110), sample(120)]);
  expect(summary(track.liveLines)).toEqual([
    ['gap', 10, 100],
    [0, 100, 110, 120],
  ]);

  reload(track, 120, [point(0), point(60), point(110)]);
  expect(summary(track.recordedLines)).toEqual([[0, 0, 60, 110]]);
  expect(summary(track.liveLines)).toEqual([['gap', 110, 120]]);

  track.extend([sample(110), sample(120), sample(130)]);
  expect(summary(track.liveLines)).toEqual([
    ['gap', 110, 120],
    [0, 120, 130],
  ]);
});

it('keeps the received positions in the gaps of each new record', () => {
  let track = trackOf(20, [point(0), point(10)]);
  track.extend([sample(20), sample(30), sample(40), sample(100), sample(110)]);

  reload(track, 100, [point(0), point(20)], [point(90), point(100)]);
  expect(summary(track.recordedLines)).toEqual([
    [0, 0, 20],
    ['gap', 20, 30],
    [0, 30, 40],
    ['gap', 40, 90],
    [0, 90, 100],
  ]);
  expect(summary(track.liveLines)).toEqual([['gap', 100, 110]]);

  // The live positions of the last record are in a gap of this one.
  reload(track, 200, [point(0), point(40)], [point(190), point(200)]);
  expect(summary(track.recordedLines)).toEqual([
    [0, 0, 40],
    ['gap', 40, 100],
    [0, 100, 110],
    ['gap', 110, 190],
    [0, 190, 200],
  ]);
  expect(summary(track.liveLines)).toEqual([]);
});

it('splits the received positions in a gap of the record at their own gaps', () => {
  let track = trackOf(20, [point(0), point(10)]);
  track.extend([sample(20), sample(30), sample(100), sample(110), sample(112, 1100, 1)]);

  reload(track, 200, [point(0), point(10)], [point(190), point(200)]);
  expect(summary(track.recordedLines)).toEqual([
    [0, 0, 10],
    ['gap', 10, 20],
    [0, 20, 30],
    ['gap', 30, 100],
    [0, 100, 110],
    ['gap', 110, 112],
    ['gap', 112, 190],
    [0, 190, 200],
  ]);
});

it('shows only the new flight after WeGlide starts a new record', () => {
  let track = trackOf(20, [point(0), point(10)]);
  track.extend([sample(20), sample(30)]);

  reload(track, 1020, [point(1000), point(1010)]);
  expect(summary(track.recordedLines)).toEqual([[0, 1000, 1010]]);
  expect(summary(track.liveLines)).toEqual([]);
  expect(track.route[0]!.milliseconds).toBe(1_000_000);
});

it('has the route of the new record after a reload', () => {
  let points = Array.from({ length: 41 }, (_, index) => point(30 * index));
  let track = trackOf(620, points.slice(0, 5), points.slice(18, 21));
  track.extend([sample(1190), sample(1200)]);
  let read = track.route;

  // The last position is still in the same minute.
  reload(track, 1200, points);
  let whole = trackOf(1200, points);
  expect(track.route).not.toEqual(read);
  expect(track.route).toEqual(whole.route);
  expect(track.recordedRouteLines).toEqual(whole.recordedRouteLines);
  expect(track.liveRouteLines).toEqual(whole.liveRouteLines);
});

it('uses the clock difference and the time of the last load', () => {
  let track = trackOf(200, [point(0, 1000), point(100, 1200)]);
  let shifted = 2_000;
  let record = {
    serverUnixMilliseconds: LONG_AGO * 1000,
    parts: [[point(0, 1000), point(100, 1200)]],
  };
  track.reload(record, LONG_AGO * 1000 + CLOCK_DIFFERENCE + shifted);

  expect(track.recordedAltitudes[0]![0]!.milliseconds).toBe(CLOCK_DIFFERENCE + shifted);
  expect(track.route[0]!.milliseconds).toBe(0);
  let { properties } = track.recordedLines.features[0]!;
  expect('strength' in properties && properties.strength.toFixed(2)).toBe('0.80');
});
