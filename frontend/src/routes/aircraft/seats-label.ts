import type { SeatLayout } from '#lib/protocol/generated/SeatLayout.js';

import { m } from '#lib/paraglide/messages.js';

/** Returns the name of the seats. `null` means that they are not known. */
export function seatsLabel(seats: SeatLayout | null): string {
  switch (seats) {
    case 'one':
      return m.seats_one();
    case 'tandem':
      return m.seats_tandem();
    case 'sideBySide':
      return m.seats_side_by_side();
    case null:
      return m.seats_unknown();
  }
}
