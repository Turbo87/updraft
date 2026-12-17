import type { MassItem } from '#lib/protocol/generated/MassItem.js';
import type { PublishedLoad } from '#lib/protocol/generated/PublishedLoad.js';
import type { TakeoffMass } from '#lib/protocol/generated/TakeoffMass.js';

/** Returns the load of a pilot who flies alone, without an empty mass of the aircraft. */
export function loadFixture(values: Partial<PublishedLoad> = {}): PublishedLoad {
  return { secondPerson: null, baggage: 0, fuelLiters: 0, takeoffMass: null, ...values };
}

/** Returns the takeoff mass of an LS 8 with a pilot of 85 kg and other items. */
export function takeoffMassFixture(items: MassItem[] = [], max: number | null = 525): TakeoffMass {
  // The core lists the equipment and the trim ballast before the pilot.
  let isEquipment = ({ part }: MassItem) =>
    part.type === 'equipment' || part.type === 'trimBallast';
  let all: MassItem[] = [
    { part: { type: 'emptyAircraft' }, kilograms: 262.5 },
    ...items.filter(isEquipment),
    { part: { type: 'pilot' }, kilograms: 85 },
    ...items.filter((item) => !isEquipment(item)),
  ];
  return {
    items: all,
    emptyMassFromPreset: false,
    totalKilograms: all.reduce((sum, item) => sum + item.kilograms, 0),
    max,
    centerOfGravity: { type: 'missing', arms: [{ type: 'emptyAircraft' }], limits: false },
  };
}
