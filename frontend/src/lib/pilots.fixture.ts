import type { Pilot } from '#lib/protocol/generated/Pilot.js';
import type { Pilots } from '#lib/protocol/generated/Pilots.js';

/** Returns the pilots of a new installation. */
export function pilotsFixture(values: Partial<Pilot> = {}): Pilots {
  let id = '00000000-0000-4000-8000-000000000003';
  return {
    activePilotId: id,
    pilots: [{ id, name: null, mass: 85, secondPersonMass: 85, ...values }],
  };
}
