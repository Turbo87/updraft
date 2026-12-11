import type { FeatureCollection } from 'geojson';
import type { UpdraftClient } from '#lib/client/index.js';
import type { WaypointFeature } from '#lib/waypoints.js';
import type { WaypointInspectionResult } from './inspection.svelte';

import { flushSync } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { FakeClient } from '#lib/client/fake.js';
import { WAYPOINT_KIND } from '#lib/waypoints.js';
import { InspectionArrivals } from './arrivals.svelte';

let dispose: (() => void) | undefined;
let urls: string[] = [];
afterEach(() => {
  dispose?.();
  dispose = undefined;
  urls.forEach((url) => URL.revokeObjectURL(url));
  urls = [];
});

function waypoint(id: string, kind: number, coordinates: [number, number]): WaypointFeature {
  return {
    type: 'Feature',
    geometry: { type: 'Point', coordinates },
    properties: {
      id,
      sourceName: 'test.cup',
      name: id,
      kind,
      elevationMeters: 0,
      frequency: '',
      notes: '',
    },
  };
}

function setup(waypoints: WaypointInspectionResult) {
  let client = new FakeClient();
  let subscribe = vi.spyOn(client as UpdraftClient, 'subscribeArrivals');
  let inputs = $state({ waypoints, generation: 1 });
  let arrivals!: InspectionArrivals;
  dispose = $effect.root(() => {
    arrivals = new InspectionArrivals({
      client,
      waypoints: () => inputs.waypoints,
      generation: () => inputs.generation,
    });
  });
  flushSync();
  return { client, subscribe, inputs, arrivals };
}

function resource(features: FeatureCollection['features']): string {
  let url = URL.createObjectURL(
    new Blob([JSON.stringify({ type: 'FeatureCollection', features })]),
  );
  urls.push(url);
  return url;
}

function arrivalFeature(id: string, properties: object): FeatureCollection['features'][number] {
  return {
    type: 'Feature',
    id,
    geometry: { type: 'Point', coordinates: [6, 50] },
    properties: {
      catalogGeneration: 1,
      kind: WAYPOINT_KIND.AIRFIELD_GRASS,
      name: id,
      ...properties,
    },
  };
}

const AIRFIELD = waypoint('1:0:0', WAYPOINT_KIND.AIRFIELD_GRASS, [6.1, 50.2]);
const OUTLANDING = waypoint('1:0:1', WAYPOINT_KIND.OUTLANDING, [6.3, 50.1]);
const TURNPOINT = waypoint('1:0:2', WAYPOINT_KIND.WAYPOINT, [7, 51]);

describe('InspectionArrivals', () => {
  it('subscribes to a box around the landable waypoints', () => {
    let { subscribe } = setup({ type: 'ready', items: [AIRFIELD, OUTLANDING, TURNPOINT] });

    expect(subscribe).toHaveBeenCalledOnce();
    expect(subscribe.mock.calls[0][0]).toEqual([6.1 - 0.01, 50.1 - 0.01, 6.3 + 0.01, 50.2 + 0.01]);
  });

  it('does not subscribe without landable waypoints', () => {
    let { subscribe, inputs } = setup({ type: 'loading' });
    inputs.waypoints = { type: 'ready', items: [TURNPOINT] };
    flushSync();
    inputs.waypoints = { type: 'failed' };
    flushSync();

    expect(subscribe).not.toHaveBeenCalled();
  });

  it('gives the arrival of each waypoint from the latest update', async () => {
    let { client, arrivals } = setup({ type: 'ready', items: [AIRFIELD, OUTLANDING] });

    client.emitArrivals({
      generation: 1,
      url: resource([
        arrivalFeature('1:0:0', {
          arrivalMarginMeters: 250.4,
          arrivalStatus: 'reachable',
          arrivalStale: true,
        }),
        arrivalFeature('1:0:1', {}),
      ]),
    });

    await vi.waitFor(() =>
      expect(arrivals.current.get('1:0:0')).toEqual({
        marginMeters: 250.4,
        status: 'reachable',
        stale: true,
      }),
    );
    expect(arrivals.current.get('1:0:1')).toBeUndefined();

    client.emitArrivals({
      generation: 1,
      url: resource([
        arrivalFeature('1:0:0', { arrivalMarginMeters: -100, arrivalStatus: 'belowReserve' }),
      ]),
    });

    await vi.waitFor(() =>
      expect(arrivals.current.get('1:0:0')).toEqual({
        marginMeters: -100,
        status: 'belowReserve',
        stale: false,
      }),
    );
  });

  it('ignores updates of another catalog generation', async () => {
    let { client, arrivals } = setup({ type: 'ready', items: [AIRFIELD] });
    let feature = arrivalFeature('1:0:0', { arrivalMarginMeters: 10, arrivalStatus: 'reachable' });

    client.emitArrivals({ generation: 2, url: resource([feature]) });
    client.emitArrivals({ generation: 1, url: resource([{ ...feature, id: 'marker' }]) });

    await vi.waitFor(() => expect(arrivals.current.get('marker')).toBeDefined());
    expect(arrivals.current.get('1:0:0')).toBeUndefined();
  });

  it('subscribes again for new waypoints and closes the old subscription', () => {
    let { subscribe, inputs } = setup({ type: 'ready', items: [AIRFIELD] });
    let close = vi.spyOn(subscribe.mock.results[0].value, 'close');

    inputs.waypoints = { type: 'ready', items: [OUTLANDING] };
    flushSync();

    expect(close).toHaveBeenCalledOnce();
    expect(subscribe).toHaveBeenCalledTimes(2);
    expect(subscribe.mock.calls[1][0]).toEqual([6.3 - 0.01, 50.1 - 0.01, 6.3 + 0.01, 50.1 + 0.01]);
  });

  it('closes the subscription on dispose', () => {
    let { subscribe } = setup({ type: 'ready', items: [AIRFIELD] });
    let close = vi.spyOn(subscribe.mock.results[0].value, 'close');

    dispose?.();
    dispose = undefined;

    expect(close).toHaveBeenCalledOnce();
  });

  it('clears the arrivals and logs an error when the subscription fails', async () => {
    let { client, subscribe, arrivals } = setup({ type: 'ready', items: [AIRFIELD] });
    client.emitArrivals({
      generation: 1,
      url: resource([
        arrivalFeature('1:0:0', { arrivalMarginMeters: 10, arrivalStatus: 'reachable' }),
      ]),
    });
    await vi.waitFor(() => expect(arrivals.current.get('1:0:0')).toBeDefined());
    let log = vi.spyOn(console, 'error').mockImplementation(() => {});
    try {
      let error = new Error('Arrival worker stopped');
      subscribe.mock.calls[0][2](error);
      flushSync();

      expect(arrivals.current.get('1:0:0')).toBeUndefined();
      expect(log).toHaveBeenCalledExactlyOnceWith('Inspector arrival subscription failed', error);
    } finally {
      log.mockRestore();
    }
  });

  it('logs an error for an invalid arrival resource', async () => {
    let { client } = setup({ type: 'ready', items: [AIRFIELD] });
    let url = URL.createObjectURL(new Blob(['invalid GeoJSON']));
    urls.push(url);
    let log = vi.spyOn(console, 'error').mockImplementation(() => {});
    try {
      client.emitArrivals({ generation: 1, url });

      await vi.waitFor(() =>
        expect(log).toHaveBeenCalledExactlyOnceWith(
          'Failed to load inspector arrivals',
          expect.any(Error),
        ),
      );
    } finally {
      log.mockRestore();
    }
  });
});
