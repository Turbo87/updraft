import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
import type { PublishedAircraftProfiles } from '#lib/protocol/generated/PublishedAircraftProfiles.js';
import type { PublishedPolar } from '#lib/protocol/generated/PublishedPolar.js';

import { ASK21_POLAR, LS8_15M_POLAR, LS8_18M_POLAR } from './polar.fixture.js';

/** Returns a configuration with the values from its preset. */
function presetConfiguration(
  id: string,
  presetConfigurationId: string,
  name: string | null,
  polar: PublishedPolar,
  wingArea: number,
): PublishedAircraftConfiguration {
  return {
    id,
    presetConfigurationId,
    name,
    presetName: name,
    polar,
    presetPolar: polar,
    wingArea,
    presetWingArea: wingArea,
  };
}

/** Returns the profiles of a new installation, with the example aircraft. */
export function aircraftFixture(): PublishedAircraftProfiles {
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
        typeName: 'LS 8',
        presetId: 'ls-8',
        presetTypeName: 'LS 8',
        configurations: [
          presetConfiguration(activeConfigurationId, '15m', '15 m', LS8_15M_POLAR, 10.5),
        ],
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
        typeName: 'LS 8',
        presetId: 'ls-8',
        presetTypeName: 'LS 8',
        configurations: [
          presetConfiguration(ls815m, '15m', '15 m', LS8_15M_POLAR, 10.5),
          presetConfiguration(
            '00000000-0000-4000-8000-000000000012',
            '18m',
            '18 m',
            LS8_18M_POLAR,
            11.4,
          ),
        ],
      },
      {
        id: '00000000-0000-4000-8000-000000000020',
        registration: 'D-0021',
        competitionId: null,
        radioIds: [],
        typeName: 'ASK 21',
        presetId: 'ask-21',
        presetTypeName: 'ASK 21',
        configurations: [
          presetConfiguration(
            '00000000-0000-4000-8000-000000000021',
            'default',
            null,
            ASK21_POLAR,
            17.95,
          ),
        ],
      },
    ],
  };
}
