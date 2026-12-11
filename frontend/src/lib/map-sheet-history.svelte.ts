import type { AfterNavigate } from '$app/navigation';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { page } from '$app/state';

const NEARBY_ROUTE = '/(map-sheet)/nearby/[latitude]/[longitude]';

/**
 * The routes that keep `openedFromMap` when the user goes from them to the map inspector.
 *
 * A detail page leads back to the map inspector. The map inspector leads to
 * itself for a new selection.
 */
const INSPECTION_ROUTES = new Set([
  NEARBY_ROUTE,
  '/(map-sheet)/airspaces/[id]',
  '/traffic/[id]',
  '/waypoints/[id]',
]);

/** Tells whether the map inspector opened from the map. */
let openedFromMap = false;

/** Records a navigation that ended on a page of the map sheet. */
export function recordNavigation({ from, type }: AfterNavigate) {
  let route = from?.route.id ?? null;
  // The first page load can be a reload or a direct URL, so the origin is unknown.
  if (type === 'enter') openedFromMap = false;
  else if (route === '/') openedFromMap = true;
  else if (route === null || !INSPECTION_ROUTES.has(route)) openedFromMap = false;
}

/**
 * Opens the map inspector at a position.
 *
 * A new selection replaces the open inspection, so that one Back closes it.
 */
export async function openNearby(position: LatLon) {
  let path = resolve(NEARBY_ROUTE, {
    latitude: position.latitudeDegrees.toFixed(6),
    longitude: position.longitudeDegrees.toFixed(6),
  });
  await goto(path, { replaceState: page.route.id === NEARBY_ROUTE });
}

/**
 * Returns to the map without a new history entry, so that Back does not open
 * the map inspector again. If the map inspector opened from the map, the map
 * is the previous history entry. Otherwise, the map replaces the current
 * entry.
 *
 * After `history.back()`, the promise resolves before the navigation ends.
 */
export async function returnToMap() {
  if (openedFromMap) history.back();
  else await goto(resolve('/'), { replaceState: true });
}
