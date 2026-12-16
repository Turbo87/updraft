import type { PublishedAircraftProfiles } from '#lib/protocol/generated/PublishedAircraftProfiles.js';

import { goto } from '$app/navigation';
import { resolve } from '$app/paths';

/** Opens the masses of the active configuration. Their Back button returns to the flight setup. */
export async function openMasses(aircraft: PublishedAircraftProfiles): Promise<void> {
  let masses = resolve('/aircraft/[id]/configurations/[configurationId]/masses', {
    id: aircraft.activeAircraftId,
    configurationId: aircraft.activeConfigurationId,
  });
  await goto(masses, { state: { openedFromFlightSetup: true } });
}
