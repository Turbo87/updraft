import type { GeoJSONSource } from 'maplibre-gl';
import type { UpdraftClient } from '#lib/client/index.js';

import { tick } from 'svelte';
import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import { FakeClient } from '#lib/client/fake.js';
import { MapState } from '#lib/map-state.svelte.js';
import { MAP_WAIT_TIMEOUT, mapProps } from './map.fixture';
import MapComponent from './Map.svelte';
import { waypointsFixture } from './waypoint.fixture';

it('updates viewport arrivals and closes subscriptions on catalog changes and unmount', async () => {
  let client = new FakeClient();
  let subscribe = vi.spyOn(client as UpdraftClient, 'subscribeArrivals');
  let mapState = new MapState();
  let waypoints = {
    generation: 1,
    sources: [{ type: 'active' as const, sourceName: 'local.cup', waypointCount: 3, warnings: [] }],
  };
  let component = await render(MapComponent, {
    ...mapProps(mapState),
    client,
    waypoints,
    testWaypointData: { type: 'FeatureCollection', features: [] },
  });
  await vi.waitFor(() => expect(subscribe).toHaveBeenCalledTimes(1), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  expect(subscribe.mock.calls[0][0]).toEqual(map.getBounds().toArray().flat());
  let subscription = subscribe.mock.results[0].value;
  let move = vi.spyOn(subscription, 'updateViewport');
  let close = vi.spyOn(subscription, 'close');
  let url = URL.createObjectURL(new Blob([JSON.stringify(waypointsFixture)]));
  try {
    client.emitArrivals({ generation: 0, url });
    await tick();
    expect(map.getSource('arrivals')).toBeUndefined();
    client.emitArrivals({ generation: 1, url });
    await vi.waitFor(() => expect(map.getSource('arrivals')).toBeDefined(), MAP_WAIT_TIMEOUT);
    let source = map.getSource('arrivals') as GeoJSONSource;
    expect(await source.getData()).toEqual(waypointsFixture);
    await vi.waitFor(() => expect(map.getLayer('arrival-symbols')).toBeDefined(), MAP_WAIT_TIMEOUT);
    expect(map.getLayer('arrival-labels')).toBeDefined();
    let invalidUrl = URL.createObjectURL(new Blob(['invalid GeoJSON']));
    let loadError = vi.spyOn(console, 'warn').mockImplementation(() => {});
    try {
      client.emitArrivals({ generation: 1, url: invalidUrl });
      await vi.waitFor(
        () =>
          expect(loadError).toHaveBeenCalledExactlyOnceWith(
            expect.stringMatching(/^Map error in source arrivals: /),
          ),
        MAP_WAIT_TIMEOUT,
      );
    } finally {
      loadError.mockRestore();
      URL.revokeObjectURL(invalidUrl);
    }
    map.jumpTo({ center: [179, 50], zoom: 6 });
    expect(move).toHaveBeenLastCalledWith(map.getBounds().toArray().flat());
    expect(map.getSource('arrivals')).toBe(source);
    move.mockClear();
    await component.rerender({ waypoints: { ...waypoints, generation: 2 } });
    map.jumpTo({ center: [10, 50] });
    expect(move).not.toHaveBeenCalled();
    await vi.waitFor(() => expect(subscribe).toHaveBeenCalledTimes(2), MAP_WAIT_TIMEOUT);
    expect(close).toHaveBeenCalledTimes(1);
    expect(map.getSource('arrivals')).toBeUndefined();
    client.emitArrivals({ generation: 2, url });
    await vi.waitFor(() => expect(map.getSource('arrivals')).toBeDefined(), MAP_WAIT_TIMEOUT);
    let error = new Error('Arrival worker stopped');
    let log = vi.spyOn(console, 'error').mockImplementation(() => {});
    try {
      subscribe.mock.calls[1][2](error);
      await vi.waitFor(() => expect(map.getSource('arrivals')).toBeUndefined(), MAP_WAIT_TIMEOUT);
      expect(log).toHaveBeenCalledExactlyOnceWith('Arrival subscription failed', error);
    } finally {
      log.mockRestore();
    }
    let removedClose = vi.spyOn(subscribe.mock.results[1].value, 'close');
    await component.rerender({ waypoints: { generation: 3, sources: [] } });
    expect(removedClose).toHaveBeenCalledTimes(1);
    await component.rerender({ waypoints: { ...waypoints, generation: 4 } });
    await vi.waitFor(() => expect(subscribe).toHaveBeenCalledTimes(3), MAP_WAIT_TIMEOUT);
    let finalClose = vi.spyOn(subscribe.mock.results[2].value, 'close');
    await component.unmount();
    expect(finalClose).toHaveBeenCalledTimes(1);
  } finally {
    URL.revokeObjectURL(url);
  }
});

it('updates the viewport only when the map gets near the edge of the area with arrivals', async () => {
  let client = new FakeClient();
  let subscribe = vi.spyOn(client as UpdraftClient, 'subscribeArrivals');
  let mapState = new MapState();
  await render(MapComponent, {
    ...mapProps(mapState),
    client,
    waypoints: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'local.cup', waypointCount: 3, warnings: [] }],
    },
    testWaypointData: { type: 'FeatureCollection', features: [] },
  });
  await vi.waitFor(() => expect(subscribe).toHaveBeenCalledTimes(1), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  let move = vi.spyOn(subscribe.mock.results[0].value, 'updateViewport');
  function visibleMap() {
    return map.getBounds().toArray().flat();
  }

  // Follow mode moves the map with one jump in each frame.
  let [west, , east] = visibleMap();
  let step = (east - west) * 0.006;
  for (let frame = 0; frame < 8; frame++) shiftEast();
  expect(move).not.toHaveBeenCalled();

  shiftEast();
  expect(move).toHaveBeenCalledExactlyOnceWith(visibleMap());

  for (let frame = 0; frame < 81; frame++) shiftEast();
  expect(move).toHaveBeenCalledTimes(10);

  map.jumpTo({ zoom: map.getZoom() - 0.5 });
  expect(move).toHaveBeenCalledTimes(11);
  expect(move).toHaveBeenLastCalledWith(visibleMap());

  // A drag has no `moveend` event before its end.
  let { lng, lat } = map.getCenter();
  map.easeTo({ center: [lng + 20 * step, lat], duration: 2000 });
  await vi.waitFor(() => expect(move).toHaveBeenCalledTimes(12), MAP_WAIT_TIMEOUT);
  expect(map.isMoving()).toBe(true);
  map.stop();

  function shiftEast() {
    let { lng, lat } = map.getCenter();
    map.jumpTo({ center: [lng + step, lat] });
  }
});

it('subscribes only near the zoom levels that show the arrivals', async () => {
  let client = new FakeClient();
  let subscribe = vi.spyOn(client as UpdraftClient, 'subscribeArrivals');
  let mapState = new MapState();
  await render(MapComponent, {
    ...mapProps(mapState),
    client,
    waypoints: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'local.cup', waypointCount: 3, warnings: [] }],
    },
    testWaypointData: { type: 'FeatureCollection', features: [] },
  });
  await vi.waitFor(() => expect(subscribe).toHaveBeenCalledTimes(1), MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  let close = vi.spyOn(subscribe.mock.results[0].value, 'close');
  map.setMinZoom(4);

  map.jumpTo({ zoom: 5.4 });
  await vi.waitFor(() => expect(close).toHaveBeenCalledTimes(1), MAP_WAIT_TIMEOUT);

  map.jumpTo({ zoom: 5.5 });
  await vi.waitFor(() => expect(subscribe).toHaveBeenCalledTimes(2), MAP_WAIT_TIMEOUT);
  expect(subscribe).toHaveBeenLastCalledWith(
    map.getBounds().toArray().flat(),
    expect.any(Function),
    expect.any(Function),
  );
});
