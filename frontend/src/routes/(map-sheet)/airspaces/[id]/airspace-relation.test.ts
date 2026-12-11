import type { AirspaceLimit } from '#lib/airspace.js';
import type { Instruments } from '#lib/protocol/generated/Instruments.js';

import { describe, expect, it } from 'vitest';

import { STANDARD_PRESSURE_HPA } from '#lib/airspace.js';
import { instrumentsFixture } from '#lib/instruments.fixture.js';
import { EMPTY_DERIVED_INSTRUMENTS } from '#lib/stores/instruments.svelte.js';
import { relativeLimits, verticalRelation } from './airspace-relation';

const UNL: AirspaceLimit = { unlimited: true };
const GND: AirspaceLimit = { referenceDatum: 0, unit: 0, value: 0 };
const agl = (value: number): AirspaceLimit => ({ referenceDatum: 0, unit: 0, value });
const msl = (value: number): AirspaceLimit => ({ referenceDatum: 1, unit: 0, value });
/** 10 000 ft, or 3048 m. */
const FL_100: AirspaceLimit = { referenceDatum: 2, unit: 6, value: 100 };

type Values = {
  altitude?: number;
  altitudeAgl?: number;
  pressureAltitude?: number;
  /** The values that are stale. */
  stale?: ('altitude' | 'altitudeAgl' | 'pressureAltitude')[];
};

function instruments({ altitude, altitudeAgl, pressureAltitude, stale = [] }: Values): Instruments {
  return instrumentsFixture({
    ...(altitudeAgl !== undefined && {
      altitudeAgl: { meters: altitudeAgl, stale: stale.includes('altitudeAgl') },
    }),
    ...(pressureAltitude !== undefined && {
      pressureAltitude: { meters: pressureAltitude, stale: stale.includes('pressureAltitude') },
    }),
    ...(altitude !== undefined && {
      derived: {
        ...EMPTY_DERIVED_INSTRUMENTS,
        altitude: { altitudeMslMeters: altitude, stale: stale.includes('altitude') },
      },
    }),
  });
}

function relation(
  lower: AirspaceLimit,
  upper: AirspaceLimit,
  values: Values,
  qnh = STANDARD_PRESSURE_HPA,
) {
  return verticalRelation(relativeLimits(lower, upper, instruments(values), qnh));
}

const below = (meters: number, stale = false) => ({ position: 'below', meters, stale });
const above = (meters: number, stale = false) => ({ position: 'above', meters, stale });
const inside = (stale = false) => ({ position: 'inside', stale });

describe('verticalRelation()', () => {
  it.each([
    [900, below(100)],
    [1000, inside()],
    [1500, inside()],
    [2000, inside()],
    [2300, above(300)],
  ])('compares MSL limits with the MSL altitude %d m', (altitude, expected) => {
    expect(relation(msl(1000), msl(2000), { altitude, pressureAltitude: 0 })).toEqual(expected);
  });

  it('converts limits in feet', () => {
    let lower: AirspaceLimit = { referenceDatum: 1, unit: 1, value: 5000 };
    expect(relation(lower, UNL, { altitude: 1500 })).toEqual(below(24));
  });

  it.each([
    [200, below(100)],
    [400, inside()],
    [900, above(400)],
  ])('compares AGL limits with the height %d m above the terrain', (altitudeAgl, expected) => {
    expect(relation(agl(300), agl(500), { altitude: 3000, altitudeAgl })).toEqual(expected);
  });

  it('compares a flight level with the pressure altitude', () => {
    expect(relation(FL_100, UNL, { altitude: 3000, pressureAltitude: 2948 }, 990)).toEqual(
      below(100),
    );
  });

  it('compares a flight level with the MSL altitude and the QNH without a pressure altitude', () => {
    expect(relation(FL_100, UNL, { altitude: 2948 })).toEqual(below(100));
    // The QNH 1003.25 hPa lowers the flight level by about 84 m.
    let result = relation(FL_100, UNL, { altitude: 2948 }, 1003.25);
    expect(result).toEqual(below(expect.closeTo(16.4, 0)));
  });

  it('prefers a fresh MSL altitude to a stale pressure altitude', () => {
    let values: Values = { altitude: 2948, pressureAltitude: 1000, stale: ['pressureAltitude'] };
    expect(relation(FL_100, UNL, values)).toEqual(below(100));
  });

  it('needs no terrain for the ground', () => {
    expect(relation(GND, msl(2000), { altitude: 1500 })).toEqual(inside());
    expect(relation(GND, msl(2000), { altitude: 2100 })).toEqual(above(100));
  });

  it('is never below the ground', () => {
    expect(relation(GND, msl(2000), { altitude: 300, altitudeAgl: -5 })).toEqual(inside());
  });

  it('is never above an unlimited airspace', () => {
    expect(relation(msl(1000), UNL, { altitude: 20_000 })).toEqual(inside());
  });

  it('is unknown if it depends on an unknown value', () => {
    expect(relation(msl(1000), msl(2000), {})).toBeNull();
    expect(relation(GND, agl(500), { altitude: 1500 })).toBeNull();
    expect(relation(agl(300), msl(2000), { altitude: 1500 })).toBeNull();
    expect(relation(FL_100, UNL, {})).toBeNull();
  });

  it('is known if it does not depend on the unknown value', () => {
    expect(relation(agl(300), msl(2000), { altitude: 2100 })).toEqual(above(100));
    expect(relation(msl(2000), FL_100, { pressureAltitude: 3148 })).toEqual(above(100));
  });

  it.each<[AirspaceLimit, AirspaceLimit, Values]>([
    [msl(1000), UNL, { altitude: 1500, stale: ['altitude'] }],
    [agl(1000), UNL, { altitudeAgl: 1500, stale: ['altitudeAgl'] }],
    [FL_100, UNL, { pressureAltitude: 3100, stale: ['pressureAltitude'] }],
  ])('is stale with a stale value for %j', (lower, upper, values) => {
    expect(relation(lower, upper, values)).toEqual(inside(true));
  });

  it('is stale only if the value that it uses is stale', () => {
    let values: Values = { altitude: 1500, pressureAltitude: 3148, stale: ['altitude'] };
    expect(relation(msl(1000), FL_100, values)).toEqual(above(100));
    expect(relation(msl(1000), FL_100, { ...values, pressureAltitude: 1500 })).toEqual(
      inside(true),
    );
  });
});
