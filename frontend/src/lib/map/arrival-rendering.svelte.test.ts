import type { StyleLayer } from 'maplibre-gl';
import type { UpdraftClient } from '#lib/client/index.js';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import { FakeClient } from '#lib/client/fake.js';
import { MapState } from '#lib/map-state.svelte.js';
import { metricUnits, settingsFixture } from '#lib/settings.fixture.js';
import { RACING_ZONES } from '#lib/task/zones.fixture.js';
import { arrivalFixture } from './arrival.fixture';
import { MAP_WAIT_TIMEOUT, mapProps } from './map.fixture';
import MapComponent from './Map.svelte';

function evaluate(layer: StyleLayer, type: 'layout' | 'paint', name: string, properties: object) {
  let values = layer[type] as {
    get(name: string): { evaluate(feature: object, state: object): { toString(): string } };
  };
  return values.get(name).evaluate({ type: 1, properties }, {}).toString();
}

it('renders arrival labels, colors and catalog filters while retaining waypoint selection', async () => {
  let client = new FakeClient();
  let subscribe = vi.spyOn(client as UpdraftClient, 'subscribeArrivals');
  let mapState = new MapState();
  let component = await render(MapComponent, {
    ...mapProps(mapState),
    client,
    waypoints: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'fields.cup', waypointCount: 6, warnings: [] }],
    },
    testWaypointData: { type: 'FeatureCollection', features: [] },
  });
  component.container.style.height = '300px';
  await vi.waitFor(
    () => expect(mapState.map?.hasImage('updraft-sdf:waypoint-airfield')).toBe(true),
    MAP_WAIT_TIMEOUT,
  );
  let map = mapState.map!;
  map.resize();
  await map.once('idle');
  await component.rerender({ testWaypointData: arrivalFixture });
  await map.once('idle');
  expect(map.hasImage('updraft-sdf:waypoint-airfield')).toBe(true);
  expect(map.queryRenderedFeatures({ layers: ['waypoint-symbols'] })).toHaveLength(6);
  expect(map.getLayoutProperty('waypoint-labels', 'text-allow-overlap')).toBeUndefined();
  expect(map.getLayoutProperty('waypoint-labels', 'text-variable-anchor')).toEqual([
    'top',
    'bottom',
  ]);
  let foreign = {
    ...arrivalFixture.features[0],
    id: '2:0:0',
    properties: { ...arrivalFixture.features[0].properties, catalogGeneration: 2 },
  };
  let resource = { ...arrivalFixture, features: [...arrivalFixture.features, foreign] };
  let url = URL.createObjectURL(new Blob([JSON.stringify(resource)]));
  try {
    client.emitArrivals({ generation: 1, url });
    await map.once('idle');
    await vi.waitFor(() => {
      expect(map.getLayer('arrival-symbols')).toBeDefined();
      expect(map.queryRenderedFeatures({ layers: ['arrival-symbols'] })).toHaveLength(6);
      expect(
        map.queryRenderedFeatures({ layers: ['waypoint-symbols', 'waypoint-labels'] }),
      ).toEqual([]);
    }, MAP_WAIT_TIMEOUT);
    expect(map.queryRenderedFeatures({ layers: ['waypoint-hit'] })).toHaveLength(6);
    let labels = map.getLayer('arrival-labels')!;
    expect(map.getLayoutProperty('arrival-labels', 'text-radial-offset')).toBe(0.5 + 8 / 12);
    let symbols = map.getLayer('arrival-symbols')!;
    let runways = map.getLayer('arrival-runways')!;
    let rows = arrivalFixture.features.map(({ properties }) => ({
      label: evaluate(labels, 'layout', 'text-field', properties!),
      color: evaluate(symbols, 'paint', 'icon-color', properties!),
      runway: evaluate(runways, 'paint', 'icon-halo-color', properties!),
    }));
    expect(rows).toMatchInlineSnapshot(`
      [
        {
          "color": "rgba(0,130,54,1)",
          "label": "Reachable
      +250m",
          "runway": "rgba(0,130,54,1)",
        },
        {
          "color": "rgba(254,154,0,1)",
          "label": "Below reserve
      -100m",
          "runway": "rgba(254,154,0,1)",
        },
        {
          "color": "rgba(193,0,7,1)",
          "label": "Unreachable
      -200m",
          "runway": "rgba(193,0,7,1)",
        },
        {
          "color": "rgba(0,130,54,1)",
          "label": "Stale
      (+250m)",
          "runway": "rgba(0,130,54,1)",
        },
        {
          "color": "rgba(112,8,231,1)",
          "label": "Unavailable",
          "runway": "rgba(112,8,231,1)",
        },
        {
          "color": "rgba(0,130,54,1)",
          "label": "At reserve
      +0m",
          "runway": "rgba(0,130,54,1)",
        },
      ]
    `);
    let unitsIdle = map.once('idle');
    await component.rerender({
      settings: settingsFixture({ units: { ...metricUnits, altitude: 'ft' } }),
    });
    expect(subscribe).toHaveBeenCalledTimes(1);
    await vi.waitFor(
      () =>
        expect(
          evaluate(
            map.getLayer('arrival-labels')!,
            'layout',
            'text-field',
            arrivalFixture.features[3].properties!,
          ),
        ).toBe('Stale\n(+820ft)'),
      MAP_WAIT_TIMEOUT,
    );
    expect(
      evaluate(map.getLayer('arrival-labels')!, 'layout', 'text-field', {
        name: 'Just below',
        arrivalMarginMeters: -0.1,
      }),
    ).toBe('Just below\n+0ft');
    await unitsIdle;
    map._fadeDuration = 300;
    // Placement opacity and anchor availability control visibility before the shader fade.
    let textOpacities = new Set<number>();
    let missingAnchors = 0;
    function recordOpacity() {
      let placement = map.style.placement;
      for (let [id, { text }] of Object.entries(placement.opacities)) {
        if (!text.placed) continue;
        textOpacities.add(text.opacity);
        if (
          map.getLayoutProperty('arrival-labels', 'text-variable-anchor') &&
          !placement.variableOffsets[Number(id)]
        ) {
          missingAnchors++;
        }
      }
    }
    map.on('render', recordOpacity);
    try {
      for (let arrivalMarginMeters of [249, 248, 247]) {
        let updated = {
          ...arrivalFixture,
          features: arrivalFixture.features.map((feature) => ({
            ...feature,
            properties: { ...feature.properties, arrivalMarginMeters },
          })),
        };
        let updateUrl = URL.createObjectURL(new Blob([JSON.stringify(updated)]));
        try {
          client.emitArrivals({ generation: 1, url: updateUrl });
          await map.once('idle');
          expect(
            map
              .queryRenderedFeatures({ layers: ['arrival-labels'] })
              .map(({ properties }) => properties.arrivalMarginMeters),
          ).toContain(arrivalMarginMeters);
        } finally {
          URL.revokeObjectURL(updateUrl);
        }
      }
    } finally {
      map.off('render', recordOpacity);
    }
    expect(textOpacities).toEqual(new Set([1]));
    expect(missingAnchors).toBe(0);
    let error = new Error('Arrival worker stopped');
    let log = vi.spyOn(console, 'error').mockImplementation(() => {});
    try {
      subscribe.mock.calls[0][2](error);
      map.fire('sourcedata', { sourceId: 'arrivals', sourceDataType: 'content' });
      await vi.waitFor(() => {
        expect(map.getSource('arrivals')).toBeUndefined();
        expect(map.queryRenderedFeatures({ layers: ['waypoint-symbols'] })).toHaveLength(6);
      }, MAP_WAIT_TIMEOUT);
      expect(log).toHaveBeenCalledExactlyOnceWith('Arrival subscription failed', error);
    } finally {
      log.mockRestore();
    }
  } finally {
    await component.unmount();
    URL.revokeObjectURL(url);
  }
});

it('hides the labels of the waypoints whose names the task editor shows', async () => {
  let client = new FakeClient();
  let mapState = new MapState();
  mapState.zoom = 12;
  let source = { sourceName: 'fields.cup', waypointCount: 6, warnings: [] };
  let [first, ...others] = arrivalFixture.features;
  let [longitudeDegrees, latitudeDegrees] = first.geometry.coordinates;
  // The name does not count, because another file can have another name for the same place.
  let target = { name: 'Task point', latitudeDegrees, longitudeDegrees, elevationMeters: 100 };
  let component = await render(MapComponent, {
    ...mapProps(mapState),
    client,
    waypoints: { generation: 1, sources: [{ type: 'active', ...source }] },
    testWaypointData: arrivalFixture,
    taskPoints: [{ id: 0, target: { type: 'waypoint', ...target } }],
    taskZones: RACING_ZONES,
    showTaskLabels: true,
  });
  let names = (layer: string) => {
    if (!mapState.map?.getLayer(layer)) return [];
    let features = mapState.map.queryRenderedFeatures({ layers: [layer] });
    return features.map(({ properties }) => properties.name).sort();
  };
  let otherNames = others.map(({ properties }) => properties!.name).sort();
  let allNames = [...otherNames, 'Reachable'].sort();

  // Both layers have their own font, which can load at different times.
  await vi.waitFor(() => {
    expect(names('waypoint-labels')).toEqual(otherNames);
    expect(names('task-point-names')).toEqual(['Task point']);
  }, MAP_WAIT_TIMEOUT);
  let url = URL.createObjectURL(new Blob([JSON.stringify(arrivalFixture)]));
  try {
    client.emitArrivals({ generation: 1, url });
    await vi.waitFor(() => expect(names('arrival-labels')).toEqual(otherNames), MAP_WAIT_TIMEOUT);
    expect(names('arrival-symbols')).toEqual(allNames);

    await component.rerender({ showTaskLabels: false });
    await vi.waitFor(() => expect(names('arrival-labels')).toEqual(allNames), MAP_WAIT_TIMEOUT);
    expect(names('task-point-names')).toEqual([]);
  } finally {
    URL.revokeObjectURL(url);
  }
});
