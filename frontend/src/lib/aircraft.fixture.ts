import type { AircraftSpeeds } from '#lib/protocol/generated/AircraftSpeeds.js';
import type { CenterOfGravityLimits } from '#lib/protocol/generated/CenterOfGravityLimits.js';
import type { Equipment } from '#lib/protocol/generated/Equipment.js';
import type { Flaps } from '#lib/protocol/generated/Flaps.js';
import type { Fuel } from '#lib/protocol/generated/Fuel.js';
import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
import type { PublishedAircraftProfiles } from '#lib/protocol/generated/PublishedAircraftProfiles.js';
import type { PublishedPolar } from '#lib/protocol/generated/PublishedPolar.js';
import type { SeatArms } from '#lib/protocol/generated/SeatArms.js';
import type { TrimBallast } from '#lib/protocol/generated/TrimBallast.js';
import type { WaterTanks } from '#lib/protocol/generated/WaterTanks.js';

import { ASK21_POLAR, LS8_15M_POLAR, LS8_18M_POLAR } from './polar.fixture.js';

const LS8_WATER_TANKS: WaterTanks = [
  { name: 'Wing', capacityLiters: 190, dump: { timeSeconds: 180 }, armMeters: 0.195 },
  { name: 'Tail', capacityLiters: 5.5, dump: { timeSeconds: 180 }, armMeters: 4.23 },
];

const LS8_EQUIPMENT: Equipment[] = [
  { name: 'Front battery', mass: 2.7, armMeters: -1.06 },
  { name: 'Fin battery', mass: 2.7, armMeters: 4.43 },
];

const LS8_TRIM_BALLAST: TrimBallast = {
  name: 'Nose',
  maxMass: 7.5,
  pieceMass: 2.5,
  armMeters: -1.66,
};

const ASK21_TRIM_BALLAST: TrimBallast = {
  name: 'Nose',
  maxMass: 12,
  pieceMass: 1,
  armMeters: -1.64,
};

const LS8_LIMITS: CenterOfGravityLimits = {
  type: 'allMasses',
  range: { forwardMeters: 0.28, cautionMeters: null, aftMeters: 0.4 },
};

const ASK21_LIMITS: CenterOfGravityLimits = {
  type: 'allMasses',
  range: { forwardMeters: 0.234, cautionMeters: null, aftMeters: 0.469 },
};

export const JS3_LIMITS: CenterOfGravityLimits = {
  type: 'byMass',
  limits: [
    { mass: 325, range: { forwardMeters: 0.27, cautionMeters: 0.366, aftMeters: 0.398 } },
    { mass: 400, range: { forwardMeters: 0.27, cautionMeters: 0.366, aftMeters: 0.398 } },
    { mass: 600, range: { forwardMeters: 0.315, cautionMeters: 0.37725, aftMeters: 0.398 } },
  ],
};

export const NO_FUEL: Fuel = {
  capacityLiters: null,
  consumptionLitersPerHour: null,
  armMeters: null,
};

export const NO_SPEEDS: AircraftSpeeds = {
  stallSpeed: null,
  minApproach: null,
  vra: null,
  va: null,
  vne: null,
  maxWinchLaunch: null,
  maxAerotow: null,
  maxLandingGear: null,
  maxAirbrake: null,
};

export const LS8_SPEEDS: AircraftSpeeds = {
  stallSpeed: { speedMetersPerSecond: 69 / 3.6, massKilograms: 384 },
  minApproach: 90 / 3.6,
  vra: 190 / 3.6,
  va: 190 / 3.6,
  vne: { speedMetersPerSecond: 280 / 3.6, constantUpToMeters: 2000, table: [] },
  maxWinchLaunch: 140 / 3.6,
  maxAerotow: 190 / 3.6,
  maxLandingGear: 280 / 3.6,
  maxAirbrake: 280 / 3.6,
};

export const NO_FLAPS: Flaps = { referenceMassKilograms: null, settings: [] };

export const JS3_FLAPS: Flaps = {
  referenceMassKilograms: 448,
  settings: [
    { name: '1', bestFromMetersPerSecond: 180 / 3.6, maxMetersPerSecond: 280 / 3.6 },
    { name: '2', bestFromMetersPerSecond: 120 / 3.6, maxMetersPerSecond: 280 / 3.6 },
    { name: '3', bestFromMetersPerSecond: 110 / 3.6, maxMetersPerSecond: 230 / 3.6 },
    { name: '4', bestFromMetersPerSecond: 90 / 3.6, maxMetersPerSecond: 165 / 3.6 },
    { name: '5', bestFromMetersPerSecond: null, maxMetersPerSecond: 165 / 3.6 },
    { name: 'L', bestFromMetersPerSecond: null, maxMetersPerSecond: 160 / 3.6 },
  ],
};

/** Returns the equipment and the trim ballast from the preset. Nothing is on board. */
function presetLoading(
  equipment: Equipment[],
  trimBallast: TrimBallast,
): Pick<PublishedAircraft, 'equipment' | 'presetEquipment' | 'trimBallast' | 'presetTrimBallast'> {
  let { maxMass, pieceMass } = trimBallast;
  return {
    equipment: equipment.map((item) => ({ item, onBoard: false })),
    presetEquipment: equipment,
    trimBallast: [{ ballast: trimBallast, pieces: 0, maxPieces: maxMass / pieceMass }],
    presetTrimBallast: [trimBallast],
  };
}

/** Returns the arms of the seats and the baggage from the preset. */
function presetArms(
  seatArms: SeatArms,
  baggageArmMeters: number,
): Pick<
  PublishedAircraft,
  'seatArms' | 'presetSeatArms' | 'baggageArmMeters' | 'presetBaggageArmMeters'
> {
  return {
    seatArms,
    presetSeatArms: seatArms,
    baggageArmMeters,
    presetBaggageArmMeters: baggageArmMeters,
  };
}

/** Returns a configuration with the values from its preset. */
function presetConfiguration(
  id: string,
  presetConfigurationId: string,
  name: string | null,
  polar: PublishedPolar,
  wingArea: number,
  waterTanks: WaterTanks,
  speeds: AircraftSpeeds,
  handicap: number,
  emptyMass: number,
  maxTakeoffMass: number,
  limits: CenterOfGravityLimits,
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
    waterTanks,
    presetWaterTanks: waterTanks,
    speeds,
    presetSpeeds: speeds,
    flaps: NO_FLAPS,
    presetFlaps: NO_FLAPS,
    dmstIndex: handicap,
    presetDmstIndex: handicap,
    olcHandicap: handicap,
    presetOlcHandicap: handicap,
    emptyMass,
    emptyMassFromPreset: true,
    presetEmptyMass: emptyMass,
    maxTakeoffMass,
    presetMaxTakeoffMass: maxTakeoffMass,
    emptyArmMeters: null,
    centerOfGravityLimits: limits,
    presetCenterOfGravityLimits: limits,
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
        seats: 'one',
        presetSeats: 'one',
        engine: { type: 'none' },
        presetEngine: { type: 'none' },
        fuel: NO_FUEL,
        presetFuel: NO_FUEL,
        fuelOnBoardLiters: 0,
        ...presetArms({ frontMeters: -0.5375, rearMeters: null }, 0.2),
        ...presetLoading(LS8_EQUIPMENT, LS8_TRIM_BALLAST),
        configurations: [
          presetConfiguration(
            activeConfigurationId,
            '15m',
            '15 m',
            LS8_15M_POLAR,
            10.5,
            LS8_WATER_TANKS,
            LS8_SPEEDS,
            108,
            270,
            525,
            LS8_LIMITS,
          ),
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
        seats: 'one',
        presetSeats: 'one',
        engine: { type: 'none' },
        presetEngine: { type: 'none' },
        fuel: NO_FUEL,
        presetFuel: NO_FUEL,
        fuelOnBoardLiters: 0,
        ...presetArms({ frontMeters: -0.5375, rearMeters: null }, 0.2),
        ...presetLoading(LS8_EQUIPMENT, LS8_TRIM_BALLAST),
        configurations: [
          presetConfiguration(
            ls815m,
            '15m',
            '15 m',
            LS8_15M_POLAR,
            10.5,
            LS8_WATER_TANKS,
            LS8_SPEEDS,
            108,
            270,
            525,
            LS8_LIMITS,
          ),
          presetConfiguration(
            '00000000-0000-4000-8000-000000000012',
            '18m',
            '18 m',
            LS8_18M_POLAR,
            11.4,
            LS8_WATER_TANKS,
            LS8_SPEEDS,
            114,
            270,
            575,
            LS8_LIMITS,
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
        seats: 'tandem',
        presetSeats: 'tandem',
        engine: { type: 'none' },
        presetEngine: { type: 'none' },
        fuel: NO_FUEL,
        presetFuel: NO_FUEL,
        fuelOnBoardLiters: 0,
        ...presetArms({ frontMeters: -1.185, rearMeters: -0.08 }, 0.25),
        ...presetLoading([], ASK21_TRIM_BALLAST),
        configurations: [
          presetConfiguration(
            '00000000-0000-4000-8000-000000000021',
            'default',
            null,
            ASK21_POLAR,
            17.95,
            [],
            NO_SPEEDS,
            92,
            360,
            600,
            ASK21_LIMITS,
          ),
        ],
      },
    ],
  };
}
