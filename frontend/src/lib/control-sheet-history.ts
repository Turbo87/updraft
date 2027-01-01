import type { AfterNavigate } from '$app/navigation';

import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { page } from '$app/state';

/** The task editor and the weather view open and close in the same way as a control sheet. */
type ControlSheetRoute =
  | '/(control-sheet)/performance'
  | '/(control-sheet)/qnh'
  | '/(control-sheet)/task-panel'
  | '/task'
  | '/weather';

/**
 * Returns the route that shows the open task to the pilot: the task panel, or the task editor while the task
 * has fewer than two points and the panel has nothing to show.
 */
export function taskRoute(pointCount: number) {
  return pointCount < 2 ? '/task' : '/(control-sheet)/task-panel';
}

/**
 * Records in the history entry of the open page whether the entry before it is
 * the Flight View or the map inspector. Call this function after each
 * navigation to the Main Menu, the task panel, or the task editor.
 *
 * A return to the entry with the system Back keeps the recorded value.
 */
export async function recordMapOrigin({ from, type }: AfterNavigate) {
  if (type === 'enter' || type === 'popstate') return;
  let route = from?.route.id;
  if (route !== '/' && !route?.startsWith('/(map-inspector)/')) return;
  let state = { openedFromMap: true, openedFromInspector: route !== '/' };
  // eslint-disable-next-line svelte/no-navigation-without-resolve -- The URL does not change.
  await goto(page.url.href, { shallow: true, replace: true, state });
}

/**
 * Opens a control sheet from the Main Menu.
 *
 * The sheet replaces the entry of the Main Menu, so that one Back returns to
 * the Flight View or the map inspector. If the Main Menu did not open from
 * there, the entry before it is another screen. The Flight View then replaces
 * the Main Menu and is the entry below the sheet.
 */
export async function openControlSheet(route: ControlSheetRoute) {
  let { openedFromMap = false, openedFromInspector } = page.state;
  if (!openedFromMap) await goto(resolve('/'), { replace: true });
  let state = { openedFromMap: true, openedFromInspector };
  await goto(resolve(route), { replace: openedFromMap, state });
}

/** Opens the performance sheet from the Flight View. One Back returns to the Flight View. */
export async function openPerformanceFromMap() {
  await goto(resolve('/(control-sheet)/performance'), { state: { openedFromMap: true } });
}

/**
 * Closes the control sheet and returns to the Flight View or the map inspector
 * below it. If the history entry does not record one of them, the Flight View
 * replaces the sheet. This is so after a direct URL or a reload, and for a task
 * editor from the Navigation page.
 */
export async function closeControlSheet() {
  if (page.state.openedFromMap) history.back();
  else await goto(resolve('/'), { replace: true });
}
