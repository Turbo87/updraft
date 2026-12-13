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

/** Returns an LS 8 with two configurations and an ASK 21. The LS 8 with 15 m is active. */
export function fleetFixture(): PublishedAircraftProfiles {
  let ls8 = '00000000-0000-4000-8000-000000000010';
  let ls815m = '00000000-0000-4000-8000-000000000011';
  return {
    activeAircraftId: ls8,
    activeConfigurationId: ls815m,
    aircraft: [
      {
        id: ls8,
        registration: 'D-0008',
        competitionId: 'L8',
        radioIds: ['DD0008', '3E0008'],
        presetId: 'ls-8',
        typeName: 'LS 8',
        configurations: [
          { id: ls815m, presetConfigurationId: '15m', name: '15 m' },
          {
            id: '00000000-0000-4000-8000-000000000012',
            presetConfigurationId: '18m',
            name: '18 m',
          },
        ],
      },
      {
        id: '00000000-0000-4000-8000-000000000020',
        registration: 'D-0021',
        competitionId: null,
        radioIds: [],
        presetId: 'ask-21',
        typeName: 'ASK 21',
        configurations: [
          {
            id: '00000000-0000-4000-8000-000000000021',
            presetConfigurationId: 'default',
            name: null,
          },
        ],
      },
    ],
  };
}
