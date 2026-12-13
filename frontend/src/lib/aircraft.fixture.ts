import type { AircraftProfiles } from '#lib/protocol/generated/AircraftProfiles.js';

/** Returns profiles with one aircraft. The default is the example aircraft. */
export function aircraftFixture(
  presetId = 'ls-8',
  presetConfigurationId = '15m',
): AircraftProfiles {
  let activeAircraftId = '00000000-0000-4000-8000-000000000001';
  let activeConfigurationId = '00000000-0000-4000-8000-000000000002';
  return {
    activeAircraftId,
    activeConfigurationId,
    aircraft: [
      {
        id: activeAircraftId,
        registration: null,
        competitionId: null,
        radioIds: [],
        presetId,
        configurations: [{ id: activeConfigurationId, presetConfigurationId }],
      },
    ],
  };
}
