import type { Position } from 'geojson';
import type { Leg } from '#lib/task/legs.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { getLocale } from '#lib/paraglide/runtime.js';
import { legBetween } from '#lib/task/legs.js';

/** A waypoint that `findWaypoints()` can find. */
export type SearchableWaypoint = {
  waypoint: WaypointFeature;
  /** The leg from the origin of the search to the waypoint, or `null` without an origin. */
  leg: Leg | null;
  spellings: Spellings;
};

/** A text in lower case without accents, once with `ü` as `u` and once with `ü` as `ue`. */
type Spellings = [short: string, long: string];

/**
 * Prepares the waypoints for `findWaypoints()`, with the nearest to `origin` first. Without an
 * origin, they are in alphabetical order.
 *
 * This is much slower than a search, so call it once for many searches.
 */
export function sortedWaypoints(
  waypoints: WaypointFeature[],
  origin: Position | null,
): SearchableWaypoint[] {
  let sorted = waypoints.map((waypoint) => ({
    waypoint,
    leg: origin && legBetween(origin, waypoint.geometry.coordinates),
    spellings: spellings(waypoint.properties.name),
  }));
  let { compare } = new Intl.Collator(getLocale());
  return sorted.sort((a, b) =>
    a.leg && b.leg
      ? a.leg.distanceMeters - b.leg.distanceMeters
      : compare(a.waypoint.properties.name, b.waypoint.properties.name),
  );
}

/**
 * Returns the first waypoints whose name contains all words of the text, up to `limit`.
 *
 * The search ignores case and accents. An umlaut also matches both spellings without one: `Brück`
 * finds `Brueck` and `Bruck`, and both find `Brück`.
 */
export function findWaypoints(
  waypoints: SearchableWaypoint[],
  text: string,
  limit: number,
): SearchableWaypoint[] {
  let words = text.split(/\s+/).map(spellings);
  let found: SearchableWaypoint[] = [];
  for (let waypoint of waypoints) {
    if (found.length === limit) break;
    let [short, long] = waypoint.spellings;
    if (words.every((word) => short.includes(word[0]) || long.includes(word[1]))) {
      found.push(waypoint);
    }
  }
  return found;
}

/** Letters that have no accent for Unicode, with the letters that a pilot can type for them. */
const LETTERS: Record<string, string> = { ß: 'ss', æ: 'ae', ø: 'ö', ł: 'l', đ: 'd' };

function spellings(text: string): Spellings {
  let lower = text.normalize('NFC').toLowerCase();
  lower = lower.replace(/[ßæøłđ]/g, (letter) => LETTERS[letter]);
  return [withoutAccents(lower), withoutAccents(lower.replace(/[äöü]/g, '$&e'))];
}

function withoutAccents(text: string): string {
  return text.normalize('NFD').replace(/\p{M}/gu, '');
}
