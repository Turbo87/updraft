import type { FlapSetting } from '#lib/protocol/generated/FlapSetting.js';

import { m } from '#lib/paraglide/messages.js';
import { isHigher } from '../speeds/speed-warnings.js';

/**
 * Returns the speed in m/s at which a faster setting becomes better, or `null` if no faster setting has
 * a known best speed. The list can have any order.
 */
export function bestUpTo(settings: FlapSetting[], index: number): number | null {
  let bestFrom = settings[index]!.bestFromMetersPerSecond;
  if (bestFrom === null) return null;
  let faster = settings
    .map((setting) => setting.bestFromMetersPerSecond)
    .filter((speed) => speed !== null)
    .filter((speed) => isHigher(speed, bestFrom));
  return faster.length > 0 ? Math.min(...faster) : null;
}

/** Returns how the speeds of a setting contradict VNE or the other settings. */
export function flapWarning(
  settings: FlapSetting[],
  index: number,
  vneMetersPerSecond: number | null,
): string | undefined {
  let { bestFromMetersPerSecond: bestFrom, maxMetersPerSecond: max } = settings[index]!;
  let highest = Math.max(bestFrom ?? 0, max ?? 0);
  if (vneMetersPerSecond !== null && isHigher(highest, vneMetersPerSecond)) {
    return m.speed_above_vne();
  }
  let name = nameKey(settings[index]!);
  if (settings.some((other, otherIndex) => otherIndex !== index && nameKey(other) === name)) {
    return m.flap_name_used();
  }
  let same = settings.slice(0, index).find(({ bestFromMetersPerSecond: other }) => {
    return (
      bestFrom !== null &&
      other !== null &&
      !isHigher(bestFrom, other) &&
      !isHigher(other, bestFrom)
    );
  });
  return same && m.flap_best_empty({ name: same.name });
}

/** Returns the name for comparisons. Uppercase and lowercase letters make no difference. */
function nameKey({ name }: FlapSetting): string {
  return name.trim().toLowerCase();
}
