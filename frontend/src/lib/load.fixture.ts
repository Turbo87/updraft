import type { MassItem } from '#lib/protocol/generated/MassItem.js';
import type { PublishedLoad } from '#lib/protocol/generated/PublishedLoad.js';
import type { TakeoffMass } from '#lib/protocol/generated/TakeoffMass.js';

/** Returns the load of a pilot who flies alone, without an empty mass of the aircraft. */
export function loadFixture(values: Partial<PublishedLoad> = {}): PublishedLoad {
  return { secondPerson: null, baggage: 0, takeoffMass: null, ...values };
}

/** Returns the takeoff mass of an LS 8 with a pilot of 85 kg and other items. */
export function takeoffMassFixture(items: MassItem[] = [], max: number | null = 525): TakeoffMass {
  let all: MassItem[] = [
    { part: { type: 'emptyAircraft' }, kilograms: 262.5 },
    { part: { type: 'pilot' }, kilograms: 85 },
    ...items,
  ];
  return {
    items: all,
    emptyMassFromPreset: false,
    totalKilograms: all.reduce((sum, item) => sum + item.kilograms, 0),
    max,
  };
}
