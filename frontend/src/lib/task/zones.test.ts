import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';

import { afterEach, describe, expect, it } from 'vitest';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { isInZone, zoneOf, zonesMatch, zoneText } from './zones';
import { DAEC_KEYHOLE, RACING_ZONES, zoneFixture } from './zones.fixture';

afterEach(() => applyLocaleSetting('en'));

describe('zoneOf()', () => {
  it('returns the own zone of a point, or the zone of the rule set for its role', () => {
    let target = { type: 'mapPosition', latitudeDegrees: 50, longitudeDegrees: 7 } as const;
    let zones = (...points: TaskPoint[]) =>
      points.map((point, index) => zoneOf(point, index, points.length, RACING_ZONES));
    let { start, turnpoint, finish } = RACING_ZONES;
    let [a, b, c, d] = [0, 1, 2, 3].map((id) => ({ id, target }));

    expect(zones(a)).toEqual([start]);
    expect(zones(a, b, c, d)).toEqual([start, turnpoint, turnpoint, finish]);
    let zone = zoneFixture();
    expect(zones(a, { ...b, zone }, c, { ...d, zone })).toEqual([start, zone, turnpoint, zone]);
  });
});

describe('zonesMatch()', () => {
  it('compares all values and accepts rounding errors', () => {
    let zone = zoneFixture();
    expect(zonesMatch(zone, { ...zone, r1Meters: 500.0001 })).toBe(true);
    expect(zonesMatch(zone, { ...zone, r1Meters: 501 })).toBe(false);
    expect(zonesMatch(zone, { ...zone, distanceToEdge: true })).toBe(false);
  });
});

describe('isInZone()', () => {
  it('counts only the full circles of a zone without a direction', () => {
    // The distances in km that belong to a zone, in the direction in which a zone with an axis of 0° opens
    let distances = (zone: Partial<Zone>) =>
      [0, 3, 10, 30].filter((kilometers) => {
        let leg = { distanceMeters: kilometers * 1000, bearingDegrees: 0 };
        return isInZone(zoneFixture({ r1Meters: 20_000, ...zone }), null, leg);
      });
    expect(distances({})).toEqual([0, 3, 10]);
    expect(distances({ a1Degrees: 45, r2Meters: 5_000, a2Degrees: 180 })).toEqual([0, 3]);
    expect(distances({ a1Degrees: 45, r2Meters: 5_000, a2Degrees: 90 })).toEqual([]);
    expect(distances({ r2Meters: 5_000 })).toEqual([10]);
    expect(distances({ r2Meters: 5_000, a2Degrees: 90 })).toEqual([0, 3, 10]);
  });
});

describe('zoneText()', () => {
  it('names a line and a cylinder with their size', () => {
    expect(zoneText(RACING_ZONES.start)).toBe('Line 20\u00a0km');
    expect(zoneText(RACING_ZONES.finish)).toBe('Cylinder 5\u00a0km');
    expect(zoneText(zoneFixture({ r2Meters: 200, a2Degrees: 180 }))).toBe('Cylinder 500\u00a0m');
    expect(zoneText(zoneFixture({ r1Meters: 499.5, line: true }))).toBe('Line 999\u00a0m');
    expect(zoneText(zoneFixture({ r1Meters: 500, line: true }))).toBe('Line 1\u00a0km');

    applyLocaleSetting('de');
    expect(zoneText(zoneFixture({ r1Meters: 12_345 }))).toBe('Zylinder 12,35\u00a0km');
  });

  it('names only the exact keyholes of the rules', () => {
    expect(zoneText(DAEC_KEYHOLE)).toBe('10\u00a0km Keyhole');
    expect(zoneText({ ...DAEC_KEYHOLE, r1Meters: null })).toBe('Open Keyhole');
    let others = [
      { r1Meters: 5_000 },
      { r2Meters: 1_000 },
      { style: 'fixed' },
      { r1Meters: null, r2Meters: 1_000 },
      { r1Meters: null, style: 'fixed' },
    ] as const;
    for (let values of others) {
      expect(zoneText({ ...DAEC_KEYHOLE, ...values })).toBe('Custom Keyhole');
    }
  });

  it('has one name for all other zones', () => {
    for (let values of [{ a1Degrees: 60 }, { a2Degrees: 0 }, { r2Meters: 0 }]) {
      expect(zoneText({ ...DAEC_KEYHOLE, ...values })).toBe('Custom Zone');
    }
    let ring = zoneFixture({ r1Meters: 10_000, r2Meters: 500 });
    expect(zoneText(ring)).toBe('Custom Zone');
  });
});
