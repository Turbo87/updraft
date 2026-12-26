import { logErrors } from '#lib/error-log.js';

/** SvelteKit calls this before it loads the code of the layouts and pages. */
export function init(): void {
  if ('__TAURI_INTERNALS__' in window) logErrors();
}
