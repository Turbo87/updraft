import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';

import { MapState } from '#lib/map-state.svelte.js';
import { settingsFixture } from '#lib/settings.fixture.js';
import { MAP_WAIT_TIMEOUT, mapProps } from './map.fixture';
import MapComponent from './Map.svelte';
import { waypointsFixture } from './waypoint.fixture';

it('renders waypoint types and removes the source when all files are removed', async () => {
  let mapState = new MapState();
  let component = await render(MapComponent, {
    ...mapProps(mapState),
    waypoints: {
      generation: 1,
      sources: [
        {
          type: 'active',
          sourceName: 'local.cup',
          waypointCount: 3,
          warnings: [],
        },
      ],
    },
    testWaypointData: waypointsFixture,
  });
  await vi.waitFor(() => {
    expect(mapState.map?.getLayer('waypoint-symbols')).toBeDefined();
    expect(mapState.map?.isSourceLoaded('waypoints')).toBe(true);
  }, MAP_WAIT_TIMEOUT);
  let map = mapState.map!;
  let targetPoint = map.project([6.186, 50.823]);
  await vi.waitFor(() => {
    let inside = map.queryRenderedFeatures([targetPoint.x, targetPoint.y + 23], {
      layers: ['waypoint-hit'],
    });
    expect(inside.map(({ properties }) => properties.id)).toEqual(['1:0:0']);
  }, MAP_WAIT_TIMEOUT);
  expect(
    map.queryRenderedFeatures([targetPoint.x, targetPoint.y + 25], {
      layers: ['waypoint-hit'],
    }),
  ).toEqual([]);
  expect(map.getPaintProperty('waypoint-hit', 'circle-radius')).toBe(
    map.getPaintProperty('traffic-hit', 'circle-radius'),
  );
  expect(map.getPaintProperty('waypoint-hit', 'circle-opacity')).toBe(0);
  let settings = settingsFixture({ developerMode: true, hitAreas: true });
  await component.rerender({ settings });
  await vi.waitFor(() => {
    expect(map.getPaintProperty('traffic-hit', 'circle-opacity')).toBe(0.2);
    expect(map.getPaintProperty('waypoint-hit', 'circle-opacity')).toBe(0.2);
  }, MAP_WAIT_TIMEOUT);
  await component.rerender({ settings: { ...settings, developerMode: false } });
  await vi.waitFor(() => {
    expect(map.getPaintProperty('traffic-hit', 'circle-opacity')).toBe(0);
    expect(map.getPaintProperty('waypoint-hit', 'circle-opacity')).toBe(0);
  }, MAP_WAIT_TIMEOUT);
  expect(
    new Set(map.querySourceFeatures('waypoints').map((feature) => feature.properties.kind)),
  ).toEqual(new Set([2, 3, 7]));
  let icons = map.getLayoutProperty('waypoint-symbols', 'icon-image') as unknown[];
  for (let kind of [2, 4, 5]) {
    expect(icons[icons.indexOf(kind) + 1]).toBe('updraft-sdf:waypoint-airfield');
  }
  expect(map.hasImage('updraft-sdf:waypoint-airfield')).toBe(true);
  expect(map.getLayer('waypoint-runways')).toBeDefined();
  await vi.waitFor(() => {
    let kinds = map
      .queryRenderedFeatures({ layers: ['waypoint-runways'] })
      .map((feature) => feature.properties.kind);
    expect(new Set(kinds)).toEqual(new Set([2, 3]));
  }, MAP_WAIT_TIMEOUT);
  expect(map.getLayoutProperty('waypoint-runways', 'icon-rotation-alignment')).toBe('map');
  expect(map.getLayer('waypoint-labels')).toBeDefined();
  map.jumpTo({ zoom: 6 });
  await vi.waitFor(() => {
    let kinds = map
      .queryRenderedFeatures({ layers: ['waypoint-symbols'] })
      .map((feature) => feature.properties.kind);
    expect(new Set(kinds)).toEqual(new Set([2, 3, 7]));
    expect(map.queryRenderedFeatures({ layers: ['waypoint-labels'] })).toEqual([]);
  }, MAP_WAIT_TIMEOUT);
  map.setMinZoom(4);
  map.jumpTo({ zoom: 5.9 });
  let layers = ['waypoint-hit', 'waypoint-symbols', 'waypoint-runways'];
  await vi.waitFor(
    () => expect(map.queryRenderedFeatures({ layers })).toEqual([]),
    MAP_WAIT_TIMEOUT,
  );
  map.jumpTo({ zoom: 11 });
  await vi.waitFor(
    () =>
      expect(map.queryRenderedFeatures({ layers: ['waypoint-labels'] }).length).toBeGreaterThan(0),
    MAP_WAIT_TIMEOUT,
  );
  map.setLayoutProperty('waypoint-labels', 'text-variable-anchor', ['top']);
  let canvas = map.getCanvas();
  let denseWaypoints = {
    ...waypointsFixture,
    features: Array.from({ length: 10 }, (_, index) => ({
      ...waypointsFixture.features[0],
      id: `dense-${index}`,
      geometry: {
        type: 'Point' as const,
        coordinates: map
          .unproject([canvas.clientWidth / 2 + (index - 5) * 20, canvas.clientHeight / 2])
          .toArray(),
      },
      properties: { ...waypointsFixture.features[0].properties, name: String(index) },
    })),
  };
  await component.rerender({ testWaypointData: denseWaypoints });
  await vi.waitFor(() => {
    expect(map.queryRenderedFeatures({ layers: ['waypoint-labels'] }).length).toBeGreaterThan(0);
    for (let label of map.queryRenderedFeatures({ layers: ['waypoint-labels'] })) {
      expect(label.properties.name).toMatch(/^\d$/);
    }
  }, MAP_WAIT_TIMEOUT);
  let paddedLabelCount = map.queryRenderedFeatures({ layers: ['waypoint-labels'] }).length;
  expect(map.hasImage('updraft-sdf:waypoint-airfield')).toBe(true);
  expect(map.hasImage('updraft-sdf:runway')).toBe(true);
  map.setLayoutProperty('waypoint-labels', 'text-padding', 2);
  await vi.waitFor(() => {
    expect(map.queryRenderedFeatures({ layers: ['waypoint-labels'] }).length).toBeGreaterThan(
      paddedLabelCount,
    );
  }, MAP_WAIT_TIMEOUT);
  await component.rerender({
    testWaypointData: {
      ...waypointsFixture,
      features: waypointsFixture.features.filter((feature) => feature.properties?.kind === 7),
    },
  });
  map.jumpTo({ zoom: 8 });
  await vi.waitFor(() => {
    let labels = map.queryRenderedFeatures({ layers: ['waypoint-labels'] });
    expect(new Set(labels.map((feature) => feature.properties.kind))).toEqual(new Set([7]));
  }, MAP_WAIT_TIMEOUT);
  await component.rerender({ waypoints: { generation: 2, sources: [] } });
  await vi.waitFor(() => expect(map.getSource('waypoints')).toBeUndefined(), MAP_WAIT_TIMEOUT);
});
