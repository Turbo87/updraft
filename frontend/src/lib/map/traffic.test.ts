import type { ErrorEvent } from 'maplibre-gl';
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
          "id": "flarm:000123",
          "label": "200 m",
          "stale": false,
          "trackDegrees": 270,
          "trafficType": "glider",
        },
        "type": "Feature",
      }
    `);
  });

  it('projects unknown track and altitude properties as null', () => {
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
          "id": "flarm:000123",
          "label": null,
          "stale": false,
          "trackDegrees": null,
          "trafficType": "glider",
        },
        "type": "Feature",
      }
    `);
  });

  it('projects a target with a whole-foot altitude label', () => {
    let feature = trafficFeature(trafficTarget('flarm:000123'), { ...METRIC, altitudeUnit: 'ft' });

    expect(feature.properties.label).toBe('656 ft');
  });
});

describe('relative altitude labels', () => {
  /** The default position of `trafficTarget()`. */
  let POSITION = { latitudeDegrees: 50.823, longitudeDegrees: 6.186 };
  /** One degree of latitude is 111,195 m. */
  let NORTH_9_999_M = { ...POSITION, latitudeDegrees: 50.823 + 9_999 / 111_195.08 };
  let NORTH_10_001_M = { ...POSITION, latitudeDegrees: 50.823 + 10_001 / 111_195.08 };

  function label(
    ownship: TrafficLabelOptions['ownship'],
    options: Partial<TrafficLabelOptions> = {},
  ): string | null {
    let target = trafficTarget('flarm:000123', { altitudeMslMeters: 1200 });
    return trafficFeature(target, { ...METRIC, ownship, ...options }).properties.label;
  }

  it.each([
    [910, '+290 m'],
    [1200, '0 m'],
    [1200.4, '0 m'],
    [1323, '−123 m'],
  ])('shows the altitude relative to an ownship at %s m', (altitudeMeters, expected) => {
    expect(label({ position: POSITION, altitudeMeters })).toBe(expected);
  });

  it('shows the relative altitude in feet', () => {
    let ownship = { position: POSITION, altitudeMeters: 1100 };
    expect(label(ownship, { altitudeUnit: 'ft' })).toBe('+328 ft');
  });

  it('shows the MSL altitude beyond the set distance', () => {
    expect(label({ position: NORTH_9_999_M, altitudeMeters: 910 })).toBe('+290 m');
    expect(label({ position: NORTH_10_001_M, altitudeMeters: 910 })).toBe('1200 m');
  });

  it('always shows the MSL altitude with a distance of 0', () => {
    let ownship = { position: POSITION, altitudeMeters: 910 };
    expect(label(ownship, { relativeAltitudeDistance: 0 })).toBe('1200 m');
  });

  it('omits an unknown target altitude', () => {
    let target = trafficTarget('flarm:000123', { altitudeMslMeters: null });
    let ownship = { position: POSITION, altitudeMeters: 910 };
    expect(trafficFeature(target, { ...METRIC, ownship }).properties.label).toBeNull();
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
    ['EL', 'D-TEST', 200, 'EL\n200 m'],
    ['', 'D-TEST', 200, 'D-TEST\n200 m'],
    ['EL', 'D-TEST', null, 'EL'],
    ['', 'D-TEST', null, 'D-TEST'],
    ['', '', 200, '200 m'],
    ['', '', null, null],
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
      expect(trafficFeature(traffic, METRIC).properties.label).toBe(expected);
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

    expect(trafficFeature(traffic, METRIC).properties.label).toBe('LIVE\n200 m');
    traffic.broadcastIdentity = { registration: 'D-LIVE' };
    expect(trafficFeature(traffic, METRIC).properties.label).toBe('D-LIVE\n200 m');
  });
});

it('adds positive smoothed climb by default in the selected vertical-speed unit', () => {
  let aircraft = trafficTarget('flarm:000123', {
    climb: { average20s: 1, average30s: 3, normalizedEma: 4, smoothed20s: 2.1 },
  });
  expect(trafficFeature(aircraft, METRIC).properties.label).toBe('200 m\n+2.1 m/s');
  expect(trafficFeature(aircraft, { ...METRIC, verticalSpeedUnit: 'kt' }).properties.label).toBe(
    '200 m\n+4.1 kt',
  );
  expect(
    trafficFeature(aircraft, { ...METRIC, verticalSpeedUnit: 'ft/min' }).properties.label,
  ).toBe('200 m\n+413 ft/min');
  for (let smoothed20s of [-1, 0, 0.01]) {
    aircraft.climb!.smoothed20s = smoothed20s;
    expect(trafficFeature(aircraft, METRIC).properties.label).toBe('200 m');
  }
  aircraft.climb!.smoothed20s = 2;
  aircraft.stale = true;
  expect(trafficFeature(aircraft, METRIC).properties.label).toBe('200 m');
});

it('switches the displayed method using estimates already on the target', () => {
  let aircraft = trafficTarget('flarm:000123', {
    climb: { average20s: 1, average30s: 3, normalizedEma: 2, smoothed20s: 4 },
  });
  expect(
    trafficFeature(aircraft, { ...METRIC, climbAverageMethod: 'average20s' }).properties.label,
  ).toBe('200 m\n+1.0 m/s');
  expect(
    trafficFeature(aircraft, { ...METRIC, climbAverageMethod: 'average30s' }).properties.label,
  ).toBe('200 m\n+3.0 m/s');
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
    expect(
      trafficFeature(aircraft, { ...METRIC, climbAverageMethod: method }).properties.label,
    ).toBe(showClimb ? '200 m\n+2.0 m/s' : '200 m');
  }
});
