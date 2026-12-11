import type { AfterNavigate } from '$app/navigation';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { page } from '$app/state';

const NEARBY_ROUTE = '/(map-sheet)/nearby/[latitude]/[longitude]';
const AIRSPACE_ROUTE = '/(map-sheet)/airspaces/[id]';

/**
 * The routes that keep `openedFromMap` when the user goes from them to the map inspector.
 *
 * A detail page leads back to the map inspector. The map inspector leads to
 * itself for a new selection.
 */
const INSPECTION_ROUTES = new Set([
  NEARBY_ROUTE,
  AIRSPACE_ROUTE,
  '/traffic/[id]',
  '/waypoints/[id]',
]);

/** Tells whether the map inspector opened from the map. */
let openedFromMap = false;

let detailsOpenedFromList = $state(false);

let selectingPosition = false;

/** Resolves the promise of `goBackToList()`. */
let finishBack: (() => void) | undefined;

/** Records a navigation that ended on a page of the map sheet. */
export function recordNavigation({ from, to, type }: AfterNavigate) {
  let route = from?.route.id ?? null;
  // The first page load can be a reload or a direct URL, so the origin is unknown.
  if (type === 'enter') {
    openedFromMap = false;
    detailsOpenedFromList = false;
  } else {
    if (route === '/') openedFromMap = true;
    else if (route === null || !INSPECTION_ROUTES.has(route)) openedFromMap = false;
    // A return from another screen, such as the menu, keeps the value.
    if (route === NEARBY_ROUTE && to?.route.id === AIRSPACE_ROUTE) detailsOpenedFromList = true;
  }

  finishBack?.();
  finishBack = undefined;
}

/**
 * Tells whether the list of the map inspector is the history entry before the
 * airspace details.
 *
 * Applies only while the airspace details are open. After a direct URL or a
 * reload, the previous entry is unknown and the value is `false`.
 */
export function canGoBackToList(): boolean {
  return detailsOpenedFromList;
}

/** Goes back from the airspace details to the list of the map inspector. */
export async function goBackToList() {
  let finished = new Promise<void>((resolve) => (finishBack = resolve));
  history.back();
  await finished;
}

/** Tells whether `openNearby()` is on its way to the new position. */
export function isSelectingPosition(): boolean {
  return selectingPosition;
}

/**
 * Opens the map inspector at a position.
 *
 * A new selection replaces the open inspection, so that one Back closes it.
 * From the airspace details, it also removes the entry of the details.
 */
export async function openNearby(position: LatLon) {
  selectingPosition = true;
  try {
    await goToNearby(position);
  } finally {
    selectingPosition = false;
  }
}

async function goToNearby(position: LatLon) {
  if (page.route.id === AIRSPACE_ROUTE) {
    if (detailsOpenedFromList) await goBackToList();
    // Puts the map below the map inspector.
    else await goto(resolve('/'), { replaceState: true });
  }
  let path = resolve(NEARBY_ROUTE, {
    latitude: position.latitudeDegrees.toFixed(6),
    longitude: position.longitudeDegrees.toFixed(6),
  });
  await goto(path, { replaceState: page.route.id === NEARBY_ROUTE });
}

/**
 * Returns to the map without a new history entry, so that Back does not open
 * the sheet again. If the map inspector opened from the map, the map is the
 * history entry before it. Otherwise, the map replaces the entry.
 *
 * After `history.back()`, the promise resolves before the navigation ends.
 */
export async function returnToMap() {
  if (page.route.id === AIRSPACE_ROUTE && detailsOpenedFromList) await goBackToList();
  if (openedFromMap) history.back();
  else await goto(resolve('/'), { replaceState: true });
}
