import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';

/** Returns the zone of the point with this index in a task with `count` points. */
export function zoneOf(zones: RuleSetZones, index: number, count: number): Zone {
  if (index === 0) return zones.start;
  return index === count - 1 ? zones.finish : zones.turnpoint;
}
