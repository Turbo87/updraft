import type { PublishedAircraftProfiles } from '#lib/protocol/generated/PublishedAircraftProfiles.js';

/** Returns profiles with one aircraft. The default is the example aircraft. */
export function aircraftFixture(
  presetId = 'ls-8',
  presetConfigurationId = '15m',
): PublishedAircraftProfiles {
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
        typeName: 'LS 8',
        configurations: [{ id: activeConfigurationId, presetConfigurationId, name: '15 m' }],
      },
    ],
  };
}
