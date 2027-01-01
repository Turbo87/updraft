import type { ResolvedPathname } from '$app/types';

import { goto } from '$app/navigation';

/**
 * Opens the parent screen of the current screen and leaves no entry of the current screen below it,
 * so that the system Back does not open the current screen again.
 *
 * This goes back to the nearest history entry with the path `parent`. If there is no such entry, the
 * parent replaces the current entry. The parent also replaces it in a webview without the Navigation
 * API, for example before Android WebView 102. One system Back can then show the same parent again.
 *
 * The function returns before the navigation ends. An open dialog stops a step back in the history,
 * so close each dialog in the same task as this call.
 */
export function goUp(parent: ResolvedPathname): void {
  let entry = findEntry(parent);
  if (!entry) {
    // eslint-disable-next-line svelte/no-navigation-without-resolve -- The path is already resolved.
    void goto(parent, { replace: true });
    return;
  }
  // A later navigation can interrupt this one, which is not an error.
  window.navigation.traverseTo(entry.key).committed?.catch(() => {});
}

/**
 * Returns the nearest entry with this path, starting with the current one. After a fast second tap on
 * the back arrow, the current entry can already be the parent, and the pilot then stays there.
 */
function findEntry(path: ResolvedPathname): NavigationHistoryEntry | undefined {
  if (!('navigation' in window) || !window.navigation.currentEntry) return undefined;
  return window.navigation
    .entries()
    .slice(0, window.navigation.currentEntry.index + 1)
    .findLast(({ url }) => url && new URL(url).pathname === path);
}
