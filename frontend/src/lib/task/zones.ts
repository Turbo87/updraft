import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';

import { m } from '#lib/paraglide/messages.js';

/** Returns the zone of the point with this index in a task with `count` points. */
export function zoneOf(zones: RuleSetZones, index: number, count: number): Zone {
  if (index === 0) return zones.start;
  return index === count - 1 ? zones.finish : zones.turnpoint;
}

/**
 * Returns the type and the size of a zone, such as `Line 20 km`. The unit is always km, because the
 * contest rules do not use the units of the settings.
 */
export function zoneText({ r1Meters, a1Degrees, line }: Zone): string {
  let kilometers = (meters: number) => `${meters / 1000}\u00a0km`;
  if (r1Meters !== null && line) return m.task_line({ length: kilometers(2 * r1Meters) });
  if (r1Meters !== null && a1Degrees === 180)
    return m.task_cylinder({ radius: kilometers(r1Meters) });
  // The keyhole of a racing task is the only sector.
  return m.task_keyhole();
}
