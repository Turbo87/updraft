import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

import { m } from '#lib/paraglide/messages.js';
import { formatDisplayQuantity, massQuantity } from '#lib/quantity.js';

/**
 * Returns the number of items and the maximum of all trim ballast, for example "2 items, trim ballast
 * up to 7.5 kg".
 */
export function equipmentSummary(
  { equipment, trimBallast }: Pick<PublishedAircraft, 'equipment' | 'trimBallast'>,
  units: UnitSettings,
): string {
  let count = equipment.length;
  let parts = [];
  if (count > 0) {
    parts.push(count === 1 ? m.equipment_summary_one() : m.equipment_summary_count({ count }));
  }
  if (trimBallast.length > 0) {
    let quantity = massQuantity(units.mass);
    let max = trimBallast.reduce((total, { ballast }) => total + ballast.maxMass, 0);
    let mass = `${formatDisplayQuantity(max, quantity)}\u00a0${quantity.unit}`;
    parts.push(
      count > 0
        ? m.equipment_summary_ballast({ mass })
        : m.equipment_summary_only_ballast({ mass }),
    );
  }
  return parts.join(', ') || m.equipment_summary_none();
}

/**
 * Returns the name of the page for the equipment and the trim ballast on board. It names only the
 * parts that the aircraft has.
 */
export function equipmentOnBoardHeading({
  equipment,
  trimBallast,
}: Pick<PublishedAircraft, 'equipment' | 'trimBallast'>): string {
  if (trimBallast.length === 0) return m.equipment_heading();
  if (equipment.length === 0) return m.trim_ballast_heading();
  return m.equipment_and_ballast_heading();
}

/** Returns the equipment and the trim ballast on board, for example "Fin battery, Nose 5 kg". */
export function equipmentOnBoardSummary(
  { equipment, trimBallast }: Pick<PublishedAircraft, 'equipment' | 'trimBallast'>,
  units: UnitSettings,
): string {
  let quantity = massQuantity(units.mass);
  let items = equipment.filter(({ onBoard }) => onBoard).map(({ item }) => item.name);
  let ballasts = trimBallast
    .filter(({ pieces }) => pieces > 0)
    .map(({ ballast, pieces }) => {
      let mass = formatDisplayQuantity(pieces * ballast.pieceMass, quantity);
      return `${ballast.name} ${mass}\u00a0${quantity.unit}`;
    });
  return [...items, ...ballasts].join(', ') || m.nothing_on_board();
}
