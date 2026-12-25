import type { WaypointFeature } from '#lib/waypoints.js';

import { expect, it } from 'vitest';

import { WAYPOINT_KIND } from '#lib/waypoints.js';
import { findWaypoints, sortedWaypoints } from './waypoint-search';

function waypoint(name: string, longitude = 6, latitude = 50): WaypointFeature {
  let id = `${name} ${longitude} ${latitude}`;
  let kind = WAYPOINT_KIND.GLIDING_AIRFIELD;
  return {
    type: 'Feature',
    geometry: { type: 'Point', coordinates: [longitude, latitude] },
    properties: {
      id,
      name,
      sourceName: 'test.cup',
      kind,
      elevationMeters: 100,
      frequency: '',
      notes: '',
    },
  };
}

/** Returns the names of the waypoints that the search finds, in the order of its results. */
function find(text: string, names: string[], limit = 50): string[] {
  let waypoints = sortedWaypoints(
    names.map((name) => waypoint(name)),
    null,
  );
  return findWaypoints(waypoints, text, limit).map(({ waypoint }) => waypoint.properties.name);
}

it('sorts the nearest waypoint first and gives the leg to it', () => {
  let waypoints = [waypoint('Far', 6, 52), waypoint('East', 7), waypoint('Here')];
  let sorted = sortedWaypoints(waypoints, [6, 50]);

  expect(sorted.map(({ waypoint }) => waypoint.properties.name)).toEqual(['Here', 'East', 'Far']);
  let [, east] = sorted;
  expect(east.leg!.distanceMeters).toBeCloseTo(71_695.219606, 6);
  expect(east.leg!.bearingDegrees).toBeCloseTo(89.616974, 6);
});

it('sorts the waypoints by name without an origin', () => {
  let sorted = sortedWaypoints(
    ['Zell', 'Übersee', 'Ulm'].map((name) => waypoint(name)),
    null,
  );

  expect(sorted.map(({ waypoint }) => waypoint.properties.name)).toEqual([
    'Übersee',
    'Ulm',
    'Zell',
  ]);
  expect(sorted[0].leg).toBeNull();
});

it.each([
  ['Merzbrück', ['Merzbruck', 'Merzbrueck', 'Merzbrück']],
  ['MERZBRÜCK', ['Merzbruck', 'Merzbrueck', 'Merzbrück']],
  ['merzbru\u0308ck', ['Merzbruck', 'Merzbrueck', 'Merzbrück']],
  ['merzbrueck', ['Merzbrueck', 'Merzbrück']],
  ['merzbruck', ['Merzbruck', 'Merzbrück']],
])('finds the spellings of an umlaut with "%s"', (text, expected) => {
  let names = ['Merzbruck', 'Merzbrueck', 'Merzbrück', 'Marburg'];
  expect(find(text, names).toSorted()).toEqual(expected);
});

it.each([
  ['Orléans', ['orleans']],
  ['Straße', ['strasse', 'STRAẞE']],
  ['Strasse', ['straße']],
  ['Łódź', ['lodz']],
  ['Ørsta', ['orsta', 'oersta', 'ørsta']],
])('finds "%s" without its special letters', (name, texts) => {
  for (let text of texts) expect(find(text, [name, 'Marburg']), text).toEqual([name]);
});

it('finds all words in any order', () => {
  let names = ['Bad Königshofen Nord', 'Königswinter', 'Bad Hersfeld'];
  expect(find(' konigs  bad ', names)).toEqual(['Bad Königshofen Nord']);
  expect(find('bad', names)).toEqual(['Bad Hersfeld', 'Bad Königshofen Nord']);
  expect(find('nowhere', names)).toEqual([]);
});

it('returns the first waypoints up to the limit, also without a text', () => {
  expect(find('', ['C', 'A', 'B'], 2)).toEqual(['A', 'B']);
  expect(find(' ', ['C', 'A', 'B'])).toEqual(['A', 'B', 'C']);
});
