import type { MassItem } from '#lib/protocol/generated/MassItem.js';
import type { MassPart } from '#lib/protocol/generated/MassPart.js';

import { m } from '#lib/paraglide/messages.js';

/** Returns the name of a part of the takeoff mass. */
export function partLabel(part: MassPart): string {
  switch (part.type) {
    case 'emptyAircraft':
      return m.mass_empty_aircraft();
    case 'equipment':
      return part.name;
    case 'trimBallast':
      return m.mass_trim_ballast({ name: part.name });
    case 'pilot':
      return m.pilot_heading();
    case 'secondPerson':
      return m.second_person_label();
    case 'baggage':
      return m.baggage_label();
    case 'fuel':
      return m.fuel_label();
    case 'water':
      return m.mass_water_tank({ tank: part.tank });
  }
}

/**
 * Returns the CSS color of a part. Both persons have the same color, and so have all tanks.
 * The equipment and the trim ballast also have one color together.
 */
export function partColor(part: MassPart): string {
  switch (part.type) {
    case 'emptyAircraft':
      return 'light-dark(var(--color-slate-600), var(--color-slate-400))';
    case 'equipment':
    case 'trimBallast':
      return 'light-dark(var(--color-amber-600), var(--color-amber-400))';
    case 'pilot':
    case 'secondPerson':
      return 'light-dark(var(--color-violet-600), var(--color-violet-400))';
    case 'baggage':
      return 'light-dark(var(--color-pink-600), var(--color-pink-400))';
    case 'fuel':
      return 'light-dark(var(--color-emerald-600), var(--color-emerald-400))';
    case 'water':
      return 'light-dark(var(--color-sky-600), var(--color-sky-400))';
  }
}

/** Returns the masses for the bar. It joins all parts with the same color. */
export function barSegments(items: MassItem[]): { color: string; kilograms: number }[] {
  let segments = new Map<string, number>();
  for (let { part, kilograms } of items) {
    let color = partColor(part);
    segments.set(color, (segments.get(color) ?? 0) + kilograms);
  }
  return [...segments].map(([color, kilograms]) => ({ color, kilograms }));
}
