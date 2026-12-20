import type { Settings } from '#lib/protocol/generated/Settings.js';

import { defaultSettings } from './settings.js';

export { metricUnits } from './settings.js';

export function settingsFixture(overrides: Partial<Settings> = {}): Settings {
  let defaults = defaultSettings();
  return {
    ...defaults,
    ...overrides,
    units: { ...defaults.units, ...overrides.units },
  };
}
