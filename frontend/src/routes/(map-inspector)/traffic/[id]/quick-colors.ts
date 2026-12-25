import type { BuddyColor } from '#lib/protocol/generated/BuddyColor.js';
import type { RadioId } from '#lib/protocol/generated/RadioId.js';
import type { TrafficRecords } from '#lib/protocol/generated/TrafficRecords.js';

import { BUDDY_COLOR_NAMES } from '#lib/buddy-colors.js';

/**
 * Returns the four colors that the details of an aircraft offer without the dialog.
 *
 * `own` is the current or the last color of the aircraft and comes first. The next colors are the
 * ones that most other buddies have. Colors with the same number of buddies keep the order of
 * `BUDDY_COLOR_NAMES`.
 */
export function quickColors(
  records: TrafficRecords,
  radioId: RadioId,
  own: BuddyColor | null,
): BuddyColor[] {
  let otherColors = Object.entries(records).map(
    ([id, { buddyColor }]) => id !== radioId && buddyColor,
  );
  let uses = (color: BuddyColor) => otherColors.filter((other) => other === color).length;
  let mostUsed = BUDDY_COLOR_NAMES.filter((color) => color !== own).sort(
    (a, b) => uses(b) - uses(a),
  );
  return [...(own ? [own] : []), ...mostUsed].slice(0, 4);
}
