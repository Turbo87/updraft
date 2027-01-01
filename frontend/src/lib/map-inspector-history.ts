import type { AfterNavigate } from '$app/navigation';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { page } from '$app/state';

const NEARBY_ROUTE = '/(map-inspector)/nearby/[latitude]/[longitude]';

let selectingPosition = false;

/** Resolves the promise of `goBackToList()`. */
let finishBack: (() => void) | undefined;

/** Tells whether a route shows the details of one object in the map inspector. */
function isDetailsRoute(route: string | null | undefined): boolean {
  return !!route?.startsWith('/(map-inspector)/') && route !== NEARBY_ROUTE;
}

/**
 * Records in the history entry of the details whether the entry before it is
 * the list. Call this function after each navigation to a page of the map
 * inspector.
 *
 * A return to the entry with the system Back keeps the recorded value.
 */
export async function recordNavigation({ from, to, type }: AfterNavigate) {
  finishBack?.();
  finishBack = undefined;

  let opensFromList = from?.route.id === NEARBY_ROUTE && isDetailsRoute(to?.route.id);
  if (type === 'popstate' || !opensFromList) return;
  let state = { openedFromList: true };
  // eslint-disable-next-line svelte/no-navigation-without-resolve -- The URL does not change.
  await goto(page.url.href, { shallow: true, replace: true, state });
}

/**
 * Tells whether the list of the map inspector is the history entry before the
 * open details.
 *
 * After a direct URL or a reload, the previous entry is unknown and the value
 * is `false`.
 */
export function canGoBackToList(): boolean {
  return page.state.openedFromList ?? false;
}

/**
 * Goes back to the entry before the open one, which must be a page of the map inspector. For the details, this is the
 * list after `canGoBackToList()`.
 */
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
 * Opens the map inspector at a tapped position. `zoom` is the map zoom at the tap.
 *
 * A new selection replaces the open inspection, so that one Back closes it.
 * From the details, it also removes their entry.
 */
export async function openNearby(position: LatLon, zoom: number) {
  selectingPosition = true;
  try {
    await goToNearby(position, zoom);
  } finally {
    selectingPosition = false;
  }
}

async function goToNearby(position: LatLon, zoom: number) {
  if (canGoBackToList()) await goBackToList();
  // Puts the map below the map inspector.
  else if (isDetailsRoute(page.route.id) && !page.state.openedFromMap) {
    await goto(resolve('/'), { replaceState: true });
  }

  let path = resolve(NEARBY_ROUTE, {
    latitude: position.latitudeDegrees.toFixed(6),
    longitude: position.longitudeDegrees.toFixed(6),
  });
  let replace = page.route.id === NEARBY_ROUTE || isDetailsRoute(page.route.id);
  // A replaced entry keeps the entry before it.
  let openedFromMap = replace ? page.state.openedFromMap : page.route.id === '/';
  await goto(path, { replace, state: { openedFromMap, tapZoom: zoom } });
}

/**
 * Opens the details of the task area whose point has this ID, from the task panel.
 *
 * The details replace the panel. When the panel opened above the map inspector, they open there as after a tap on their
 * row in the results, or they replace the open details. The history thus never has two details.
 */
export async function openAreaFromPanel(id: number) {
  if (page.state.openedFromInspector) await goBackToList();
  let fromList = page.route.id === NEARBY_ROUTE;
  let path = resolve('/(map-inspector)/areas/[id]', { id: String(id) });
  await goto(path, { replace: !fromList, state: fromList ? {} : page.state });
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
  if (canGoBackToList()) await goBackToList();
  if (page.state.openedFromMap) history.back();
  else await goto(resolve('/'), { replaceState: true });
}
