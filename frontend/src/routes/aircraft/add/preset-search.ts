import type { AircraftPresetFamily } from '#lib/protocol/generated/AircraftPresetFamily.js';

/**
 * Returns the letters and digits of a name or a registration, for comparisons
 * that ignore case, hyphens, spaces, and accents.
 */
export function comparisonKey(text: string): string {
  return text
    .normalize('NFD')
    .toLowerCase()
    .replaceAll(/[^a-z0-9]/g, '');
}

/**
 * Returns the families and variants that contain the text. A match of the family
 * name keeps all its variants.
 */
export function searchPresets(
  families: AircraftPresetFamily[],
  text: string,
): AircraftPresetFamily[] {
  let key = comparisonKey(text);
  if (!key) return families;
  return families.flatMap((family) => {
    if (comparisonKey(family.name).includes(key)) return [family];
    let presets = family.presets.filter(({ name, alternativeNames }) =>
      [name, ...alternativeNames].some((entry) => comparisonKey(entry).includes(key)),
    );
    return presets.length > 0 ? [{ ...family, presets }] : [];
  });
}
