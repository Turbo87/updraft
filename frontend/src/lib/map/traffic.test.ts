import type { ErrorEvent } from 'maplibre-gl';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficLabelOptions } from './traffic';

import { describe, expect, it, vi } from 'vitest';

import { trafficTarget } from '#lib/traffic.fixture.js';
import {
  applyTrafficSourceUpdate,
  trafficFeature,
  trafficFeatureCollection,
  trafficSourceDiff,
} from './traffic';

const METRIC: TrafficLabelOptions = {
  altitudeUnit: 'm',
  verticalSpeedUnit: 'm/s',
  climbAverageMethod: 'smoothed20s',
  ownship: null,
  relativeAltitudeDistance: 10_000,
};

/** Returns the complete text of a label. */
function label(target: PublishedTrafficTarget, options: Partial<TrafficLabelOptions> = {}): string {
  let { name, altitude, climb } = trafficFeature(target, { ...METRIC, ...options }).properties;
  return name + altitude + climb;
}

describe('trafficFeature', () => {
  it('projects a target with a whole-meter altitude label', () => {
    let feature = trafficFeature(
      trafficTarget('flarm:000123', { altitudeMslMeters: 200.4 }),
      METRIC,
    );

    expect(feature).toMatchInlineSnapshot(`
      {
        "geometry": {
          "coordinates": [
            6.186,
            50.823,
          ],
          "type": "Point",
        },
        "id": "flarm:000123",
        "properties": {
          "alarmLevel": "none",
          "altitude": "200 m",
          "climb": "",
          "climbMetersPerSecond": null,
          "id": "flarm:000123",
          "name": "",
          "stale": false,
          "trackDegrees": 270,
          "trafficType": "glider",
        },
        "type": "Feature",
      }
    `);
  });

  it('projects an unknown track as null and an unknown altitude as empty text', () => {
    let feature = trafficFeature(
      trafficTarget('flarm:000123', { trackDegrees: null, altitudeMslMeters: null }),
      METRIC,
    );

    expect(feature).toMatchInlineSnapshot(`
      {
        "geometry": {
          "coordinates": [
            6.186,
            50.823,
          ],
          "type": "Point",
        },
        "id": "flarm:000123",
        "properties": {
          "alarmLevel": "none",
          "altitude": "",
          "climb": "",
          "climbMetersPerSecond": null,
          "id": "flarm:000123",
          "name": "",
          "stale": false,
          "trackDegrees": null,
          "trafficType": "glider",
        },
        "type": "Feature",
      }
    `);
  });

  it('projects a target with a whole-foot altitude label', () => {
    expect(label(trafficTarget('flarm:000123'), { altitudeUnit: 'ft' })).toBe('656 ft');
  });
});

describe('relative altitude labels', () => {
  /** The default position of `trafficTarget()`. */
  let POSITION = { latitudeDegrees: 50.823, longitudeDegrees: 6.186 };
  /** One degree of latitude is 111,195 m. */
  let NORTH_9_999_M = { ...POSITION, latitudeDegrees: 50.823 + 9_999 / 111_195.08 };
  let NORTH_10_001_M = { ...POSITION, latitudeDegrees: 50.823 + 10_001 / 111_195.08 };

  let target = trafficTarget('flarm:000123', { altitudeMslMeters: 1200 });

  it.each([
    [910, '+290 m'],
    [1200, '0 m'],
    [1200.4, '0 m'],
    [1323, '−123 m'],
  ])('shows the altitude relative to an ownship at %s m', (altitudeMeters, expected) => {
    expect(label(target, { ownship: { position: POSITION, altitudeMeters } })).toBe(expected);
  });

  it('shows the relative altitude in feet', () => {
    let ownship = { position: POSITION, altitudeMeters: 1100 };
    expect(label(target, { ownship, altitudeUnit: 'ft' })).toBe('+328 ft');
  });

  it('shows the MSL altitude beyond the set distance', () => {
    expect(label(target, { ownship: { position: NORTH_9_999_M, altitudeMeters: 910 } })).toBe(
      '+290 m',
    );
    expect(label(target, { ownship: { position: NORTH_10_001_M, altitudeMeters: 910 } })).toBe(
      '1200 m',
    );
  });

  it('always shows the MSL altitude with a distance of 0', () => {
    let ownship = { position: POSITION, altitudeMeters: 910 };
    expect(label(target, { ownship, relativeAltitudeDistance: 0 })).toBe('1200 m');
  });

  it('omits an unknown target altitude', () => {
    let ownship = { position: POSITION, altitudeMeters: 910 };
    expect(label({ ...target, altitudeMslMeters: null }, { ownship })).toBe('');
  });
});

describe('trafficFeatureCollection', () => {
  it('contains one point per target', () => {
    let first = trafficTarget('flarm:000001');
    let second = trafficTarget('icao:000002');

    expect(trafficFeatureCollection([first, second], METRIC).features.length).toEqual(2);
  });
});

describe('trafficSourceDiff', () => {
  it('adds a new target', () => {
    let added = trafficTarget('flarm:000001');

    expect(trafficSourceDiff({ upserts: [added], removed: [] }, METRIC)).toEqual({
      add: [trafficFeature(added, METRIC)],
    });
  });

  it('upserts a complete existing target without source state', () => {
    let updated = trafficTarget('flarm:000001', {
      position: { latitudeDegrees: 50.824, longitudeDegrees: 6.187 },
      trafficType: 'towPlane',
      alarmLevel: 'important',
      stale: true,
      trackDegrees: 90,
      altitudeMslMeters: 500,
    });

    expect(trafficSourceDiff({ upserts: [updated], removed: [] }, METRIC)).toEqual({
      add: [trafficFeature(updated, METRIC)],
    });
  });

  it('writes null properties for an updated target without property removal', () => {
    let updated = trafficTarget('flarm:000001', {
      trackDegrees: null,
      altitudeMslMeters: null,
    });

    let diff = trafficSourceDiff({ upserts: [updated], removed: [] }, METRIC);

    expect(diff).toEqual({
      add: [trafficFeature(updated, METRIC)],
    });
  });

  it('removes a target without another source operation', () => {
    let removed = 'flarm:000001';

    expect(trafficSourceDiff({ upserts: [], removed: [removed] }, METRIC)).toEqual({
      remove: ['flarm:000001'],
    });
  });
});

describe('applyTrafficSourceUpdate', () => {
  it('rebuilds the complete current map for a snapshot', async () => {
    let current = trafficTarget('flarm:000002');
    let source = {
      setData: vi.fn(async () => {}),
      updateData: vi.fn(async () => {}),
      on: vi.fn(() => ({ unsubscribe: vi.fn() })),
    };

    await applyTrafficSourceUpdate(
      source,
      { type: 'snapshot', value: [current] },
      new Map([['flarm:000002', current]]),
      METRIC,
    );

    expect(source.setData).toHaveBeenCalledExactlyOnceWith(
      trafficFeatureCollection([current], METRIC),
    );
    expect(source.updateData).not.toHaveBeenCalled();
  });

  it('applies a delta without reading previous source state', async () => {
    let updated = trafficTarget('flarm:000001', { trackDegrees: 90 });
    let delta = { upserts: [updated], removed: [] };
    let source = {
      setData: vi.fn(async () => {}),
      updateData: vi.fn(async () => {}),
      on: vi.fn(() => ({ unsubscribe: vi.fn() })),
    };

    await applyTrafficSourceUpdate(
      source,
      { type: 'delta', value: delta },
      new Map([['flarm:000001', updated]]),
      METRIC,
    );

    expect(source.updateData).toHaveBeenCalledExactlyOnceWith(trafficSourceDiff(delta, METRIC));
    expect(source.setData).not.toHaveBeenCalled();
  });

  it('warns once and rebuilds the exact current map after a rejected delta', async () => {
    let updated = trafficTarget('flarm:000001', { trackDegrees: 90 });
    let error = new Error('worker update failed');
    let source = {
      setData: vi.fn(async () => {}),
      updateData: vi.fn(async () => {
        throw error;
      }),
      on: vi.fn(() => ({ unsubscribe: vi.fn() })),
    };
    let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});

    await applyTrafficSourceUpdate(
      source,
      { type: 'delta', value: { upserts: [updated], removed: [] } },
      new Map([['flarm:000001', updated]]),
      METRIC,
    );

    expect(warn).toHaveBeenCalledExactlyOnceWith(
      'Traffic source update failed. Rebuilding the source.',
      error,
    );
    expect(source.setData).toHaveBeenCalledExactlyOnceWith(
      trafficFeatureCollection([updated], METRIC),
    );

    warn.mockRestore();
  });

  it('warns once and rebuilds when a resolved delta emits a source error', async () => {
    let updated = trafficTarget('flarm:000001', { trackDegrees: 90 });
    let error = new Error('worker update failed');
    let errorListener: ((event: ErrorEvent) => void) | undefined;
    let unsubscribe = vi.fn();
    let source = {
      setData: vi.fn(async () => {}),
      updateData: vi.fn(async () => {
        errorListener?.({ error, type: 'error' });
      }),
      on: vi.fn((_type: 'error', listener: (event: ErrorEvent) => void) => {
        errorListener = listener;
        return { unsubscribe };
      }),
    };
    let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});

    await applyTrafficSourceUpdate(
      source,
      { type: 'delta', value: { upserts: [updated], removed: [] } },
      new Map([['flarm:000001', updated]]),
      METRIC,
    );

    expect(warn).toHaveBeenCalledExactlyOnceWith(
      'Traffic source update failed. Rebuilding the source.',
      error,
    );
    expect(source.setData).toHaveBeenCalledExactlyOnceWith(
      trafficFeatureCollection([updated], METRIC),
    );
    expect(unsubscribe).toHaveBeenCalledOnce();

    warn.mockRestore();
  });
});

describe('traffic identity labels', () => {
  it.each([
    ['EL', 'D-TEST', 200, 'EL  200 m'],
    ['', 'D-TEST', 200, 'D-TEST  200 m'],
    ['EL', 'D-TEST', null, 'EL'],
    ['', 'D-TEST', null, 'D-TEST'],
    ['', '', 200, '200 m'],
    ['', '', null, ''],
  ])(
    'formats callsign %s, registration %s, and altitude %s',
    (callSign, registration, altitudeMslMeters, expected) => {
      let traffic = trafficTarget('flarm:ABC123', {
        altitudeMslMeters,
        flarmnet: {
          flarmId: 'ABC123',
          callSign,
          registration,
          planeType: '',
          pilotName: '',
          airfield: '',
          frequency: '',
        },
      });
      expect(label(traffic)).toBe(expected);
    },
  );

  it('prefers broadcast callsign and registration over FlarmNet', () => {
    let traffic = trafficTarget('flarm:ABC123', {
      broadcastIdentity: { callsign: 'LIVE', registration: 'D-LIVE' },
      flarmnet: {
        flarmId: 'ABC123',
        callSign: 'DB',
        registration: 'D-DATA',
        planeType: '',
        pilotName: '',
        airfield: '',
        frequency: '',
      },
    });

    expect(label(traffic)).toBe('LIVE  200 m');
    traffic.broadcastIdentity = { registration: 'D-LIVE' };
    expect(label(traffic)).toBe('D-LIVE  200 m');
  });
});

describe('traffic climb labels', () => {
  let aircraft = trafficTarget('flarm:000123', {
    climb: { average20s: 1, average30s: -3, normalizedEma: 4, smoothed20s: 2.14 },
  });

  it.each([
    ['m/s', 2.14, '200 m  +2.1'],
    ['m/s', -0.8, '200 m  −0.8'],
    ['m/s', 0.04, '200 m  0.0'],
    ['kt', 2.14, '200 m  +4.2'],
    ['ft/min', 2.14, '200 m  +420'],
    ['ft/min', -1.5, '200 m  −300'],
    ['ft/min', 0.02, '200 m  0'],
  ] as const)('shows the climb in %s without a unit for %s m/s', (unit, smoothed20s, expected) => {
    let target = { ...aircraft, climb: { ...aircraft.climb!, smoothed20s } };
    expect(label(target, { verticalSpeedUnit: unit })).toBe(expected);
  });

  it('keeps the climb in m/s for the color', () => {
    let { properties } = trafficFeature(aircraft, { ...METRIC, verticalSpeedUnit: 'kt' });
    expect(properties.climbMetersPerSecond).toBe(2.14);
  });

  it('shows the climb after the name without an altitude', () => {
    let target = { ...aircraft, altitudeMslMeters: null, broadcastIdentity: { callsign: 'AB' } };
    expect(label(target)).toBe('AB  +2.1');
  });

  it('omits the climb of a stale target', () => {
    expect(label({ ...aircraft, stale: true })).toBe('200 m');
  });

  it('switches the displayed method using estimates already on the target', () => {
    expect(label(aircraft, { climbAverageMethod: 'average20s' })).toBe('200 m  +1.0');
    expect(label(aircraft, { climbAverageMethod: 'average30s' })).toBe('200 m  −3.0');
  });
});

it.each([
  ['unknown', true],
  ['glider', true],
  ['hangGlider', true],
  ['paraglider', true],
  ['towPlane', false],
  ['helicopter', false],
  ['skydiver', false],
  ['dropPlane', false],
  ['pistonAircraft', false],
  ['jetAircraft', false],
  ['balloon', false],
  ['airship', false],
  ['uav', false],
  ['staticObstacle', false],
] as const)('filters map climb labels for %s traffic', (trafficType, showClimb) => {
  let aircraft = trafficTarget('flarm:000123', {
    trafficType,
    climb: { average20s: 2, average30s: 2, normalizedEma: 2, smoothed20s: 2 },
  });
  for (let method of ['average20s', 'average30s', 'normalizedEma', 'smoothed20s'] as const) {
    expect(label(aircraft, { climbAverageMethod: method })).toBe(
      showClimb ? '200 m  +2.0' : '200 m',
    );
  }
});
