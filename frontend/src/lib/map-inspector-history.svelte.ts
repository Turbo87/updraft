import type { AfterNavigate } from '$app/navigation';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { page } from '$app/state';

const NEARBY_ROUTE = '/(map-inspector)/nearby/[latitude]/[longitude]';
const AIRSPACE_ROUTE = '/(map-inspector)/airspaces/[id]';

let detailsOpenedFromList = $state(false);

let selectingPosition = false;

/** Resolves the promise of `goBackToList()`. */
let finishBack: (() => void) | undefined;

/** Records a navigation that ended on a page of the map inspector. */
export function recordNavigation({ from, to, type }: AfterNavigate) {
  let route = from?.route.id ?? null;
  // The first page load can be a reload or a direct URL, so the origin is unknown.
  // A return from another screen, such as the menu, keeps the value.
  if (type === 'enter') detailsOpenedFromList = false;
  else if (route === NEARBY_ROUTE && to?.route.id === AIRSPACE_ROUTE) detailsOpenedFromList = true;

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
  let replace = page.route.id === NEARBY_ROUTE;
  // A replaced entry keeps the entry before it.
  let openedFromMap = replace ? page.state.openedFromMap : page.route.id === '/';
  await goto(path, { replace, state: { openedFromMap } });
}

/**
 * Returns to the map without a new history entry, so that Back does not open
 * the sheet again. If the history entry records that the map inspector opened
 * from the map, the map is the entry before it. Otherwise, the map replaces the
 * entry.
 *
 * After `history.back()`, the promise resolves before the navigation ends.
 */
export async function returnToMap() {
  if (page.route.id === AIRSPACE_ROUTE && detailsOpenedFromList) await goBackToList();
  if (page.state.openedFromMap) history.back();
  else await goto(resolve('/'), { replaceState: true });
}
