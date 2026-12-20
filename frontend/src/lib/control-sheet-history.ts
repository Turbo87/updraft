import type { AfterNavigate } from '$app/navigation';

import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { page } from '$app/state';

/** The weather view opens and closes in the same way as a control sheet. */
type ControlSheetRoute = '/(control-sheet)/performance' | '/(control-sheet)/qnh' | '/weather';

/**
 * Records in the history entry of the Main Menu whether the entry before it is
 * the Flight View or the map inspector. Call this function after each
 * navigation to the Main Menu.
 *
 * A return to the entry with the system Back keeps the recorded value.
 */
export async function recordMenuOrigin({ from, type }: AfterNavigate) {
  if (type === 'enter' || type === 'popstate') return;
  let route = from?.route.id;
  if (route !== '/' && !route?.startsWith('/(map-inspector)/')) return;
  await goto(resolve('/menu'), { shallow: true, replace: true, state: { openedFromMap: true } });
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
  let { openedFromMap = false } = page.state;
  if (!openedFromMap) await goto(resolve('/'), { replace: true });
  await goto(resolve(route), { replace: openedFromMap, state: { openedFromMap: true } });
}

/** Opens the performance sheet from the Flight View. One Back returns to the Flight View. */
export async function openPerformanceFromMap() {
  await goto(resolve('/(control-sheet)/performance'), { state: { openedFromMap: true } });
}

/**
 * Closes the control sheet and returns to the entry below it. After a direct
 * URL or a reload, that entry is unknown, and the Flight View replaces the
 * sheet.
 */
export async function closeControlSheet() {
  if (page.state.openedFromMap) history.back();
  else await goto(resolve('/'), { replace: true });
}
