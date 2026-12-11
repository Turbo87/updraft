import { m } from '#lib/paraglide/messages.js';

/**
 * The level of an airspace warning.
 *
 * Each level has the colors `--color-warning-<level>-surface` and
 * `--color-warning-<level>-text` in `theme.css`.
 */
export type WarningLevel = 'inside' | 'near' | 'approaching';

/** The names of the warning levels for screen readers, which cannot see the colors. */
export const WARNING_LABELS: Record<WarningLevel, () => string> = {
  inside: m.airspace_warning_inside,
  near: m.airspace_warning_near,
  approaching: m.airspace_warning_approaching,
};
