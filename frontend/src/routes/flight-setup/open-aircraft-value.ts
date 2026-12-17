import type { MassPart } from '#lib/protocol/generated/MassPart.js';
import type { PublishedAircraftProfiles } from '#lib/protocol/generated/PublishedAircraftProfiles.js';

import { goto } from '$app/navigation';
import { resolve } from '$app/paths';

/** The mass or the arm of a part of the aircraft, or the limits of the center of gravity. */
export type AircraftValue = MassPart | 'limits';

/**
 * Opens the page that changes a value of the active aircraft or its active configuration. The Back
 * button of this page returns to the flight setup.
 */
export function openAircraftValue(
  { activeAircraftId: id, activeConfigurationId: configurationId }: PublishedAircraftProfiles,
  value: AircraftValue,
): Promise<void> {
  let ids = { id, configurationId };
  let options = { state: { openedFromFlightSetup: true } };
  if (value === 'limits') {
    return goto(
      resolve('/aircraft/[id]/configurations/[configurationId]/center-of-gravity', ids),
      options,
    );
  }
  switch (value.type) {
    case 'emptyAircraft':
      return goto(resolve('/aircraft/[id]/configurations/[configurationId]/masses', ids), options);
    case 'water':
      return goto(
        resolve('/aircraft/[id]/configurations/[configurationId]/water-ballast', ids),
        options,
      );
    case 'equipment':
    case 'trimBallast':
      return goto(resolve('/aircraft/[id]/equipment', { id }), options);
    case 'pilot':
    case 'secondPerson':
    case 'baggage':
      return goto(resolve('/aircraft/[id]/seats', { id }), options);
    case 'fuel':
      return goto(resolve('/aircraft/[id]/engine', { id }), options);
  }
}
