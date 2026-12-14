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
