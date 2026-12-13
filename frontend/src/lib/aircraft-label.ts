import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';

import { m } from '#lib/paraglide/messages.js';

/**
 * The registration that the UI shows for the example aircraft. The core does
 * not store it, so it is never used as an identity.
 */
const EXAMPLE_REGISTRATION = 'D-1234';

export function aircraftRegistration(aircraft: PublishedAircraft): string {
  return aircraft.registration ?? EXAMPLE_REGISTRATION;
}

/** Returns the name of the type, and marks the example aircraft. */
export function aircraftType(aircraft: PublishedAircraft): string {
  let type = aircraft.typeName ?? m.unknown_aircraft_type();
  return aircraft.registration === null ? m.example_aircraft({ type }) : type;
}
