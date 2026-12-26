import type { Locale } from '#lib/protocol/generated/Locale.js';

import { getLocale, overwriteGetLocale } from '#lib/paraglide/runtime.js';

/** The locale from the language of the device. The page uses it while the settings have none. */
export const automaticLocale: Locale = getLocale();
let locale = $state<Locale>(automaticLocale);
overwriteGetLocale(() => locale);

export function applyLocaleSetting(configured: Locale | null): void {
  locale = configured ?? automaticLocale;
}
