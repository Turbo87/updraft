import type { FeatureCollection } from 'geojson';
import type { LngLatLike, MapGeoJSONFeature, Map as MapLibreMap } from 'maplibre-gl';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';

import { flushSync } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { MapState } from '#lib/map-state.svelte.js';
import { AirspaceStore } from '#lib/stores/airspace.svelte.js';
import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { WaypointsStore } from '#lib/stores/waypoints.svelte.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import { WAYPOINT_KIND } from '#lib/waypoints.js';
import { MapInspection } from './inspection.svelte';

const POSITION: LatLon = { latitudeDegrees: 50.823, longitudeDegrees: 6.186 };
const OTHER_POSITION: LatLon = { latitudeDegrees: 50.83, longitudeDegrees: 6.19 };
const AIRSPACE_DATA: FeatureCollection = {
  type: 'FeatureCollection',
  features: ['1:0:0', '1:0:1', '2:0:0', '12:0:0'].map(airspaceFeature),
};

type Listener = (event: object) => void;
type Hit = { layer: string; position: LatLon; feature: Partial<MapGeoJSONFeature> };

/** Implements the part of the MapLibre map that the inspection uses. */
class FakeMap {
  listeners = new Map<string, Set<Listener>>();
  /** The loaded state of each source on the map. */
  sources = new Map<string, boolean>();
  layers = new Set<string>();
  hits: Hit[] = [];
  /** The data that `getData()` of the airspace source gives. */
  airspaceData: Promise<FeatureCollection> = Promise.resolve(AIRSPACE_DATA);

  on(type: string, listener: Listener) {
    let listeners = this.listeners.get(type) ?? new Set();
    listeners.add(listener);
    this.listeners.set(type, listeners);
    return this;
  }

  off(type: string, listener: Listener) {
    this.listeners.get(type)?.delete(listener);
    return this;
  }

  fire(type: string, event: object = {}) {
    for (let listener of [...(this.listeners.get(type) ?? [])]) listener(event);
    flushSync();
  }

  /** The number of `triggerRepaint()` calls. */
  repaints = 0;

  triggerRepaint() {
    this.repaints += 1;
  }

  getSource(id: string) {
    if (!this.sources.has(id)) return undefined;
    return { getData: () => (id === 'airspace' ? this.airspaceData : Promise.reject()) };
  }

  isSourceLoaded(id: string) {
    return this.sources.get(id) ?? false;
  }

  getLayer(id: string) {
    return this.layers.has(id) ? {} : undefined;
  }

  project(lngLat: LngLatLike) {
    let [x, y] = lngLat as [number, number];
    return { x, y };
  }

  queryRenderedFeatures(point: { x: number; y: number }, options: { layers: string[] }) {
    return this.hits
      .filter(
        (hit) =>
          options.layers.includes(hit.layer) &&
          hit.position.longitudeDegrees === point.x &&
          hit.position.latitudeDegrees === point.y,
      )
      .map((hit) => hit.feature);
  }

  /** Adds a loaded source with its hit layer. */
  addSource(source: string, layer: string) {
    this.sources.set(source, true);
    this.layers.add(layer);
  }
}

let dispose: (() => void) | undefined;
afterEach(() => dispose?.());

function setup() {
  let map = new FakeMap();
  let airspace = new AirspaceStore();
  let waypoints = new WaypointsStore();
  let mapState = new MapState();
  let traffic = new TrafficStore();
  let inputs = $state<{
    map: FakeMap | undefined;
    position: LatLon | null;
    /** The position inspection, like the route page passes it. */
    ground: { elevation: number | null } | undefined;
  }>({
    map,
    position: POSITION,
    ground: { elevation: null },
  });
  let inspection!: MapInspection;
  dispose = $effect.root(() => {
    inspection = new MapInspection({
      map: () => inputs.map as unknown as MapLibreMap | undefined,
      position: () => inputs.position,
      groundElevation: () => inputs.ground?.elevation,
      airspace,
      waypoints,
      waypointSourceStatus: () => mapState.waypointSourceStatus,
      traffic,
    });
  });
  flushSync();
  return { map, airspace, waypoints, mapState, traffic, inputs, inspection };
}

function airspaceFeature(id: string) {
  return {
    type: 'Feature' as const,
    id,
    geometry: {
      type: 'Polygon' as const,
      coordinates: [
        [
          [6, 50],
          [7, 50],
          [7, 51],
          [6, 50],
        ],
      ],
    },
    properties: { id, name: `Airspace ${id}`, lowerLimit: { unlimited: true } },
  };
}

function airspaceHit(id: string, position = POSITION): Hit {
  return { layer: 'airspace-hit', position, feature: { id, properties: { id } } };
}

function ready(...ids: string[]) {
  return { type: 'ready', items: ids.map(airspaceFeature) };
}

function activateAirspace(airspace: AirspaceStore, generation = 1) {
  airspace.current = {
    generation,
    sources: [{ type: 'active', sourceName: 'airspace.txt', airspaceCount: 1 }],
  };
  airspace.initialized = true;
  flushSync();
}

describe('airspaces', () => {
  it('waits for the airspace store and the map', async () => {
    let { map, airspace, inputs, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0')];
    inputs.map = undefined;
    activateAirspace(airspace);
    expect(inspection.airspaces).toEqual({ type: 'loading' });

    inputs.map = map;
    flushSync();
    await expect.poll(() => inspection.airspaces).toEqual(ready('1:0:0'));
  });

  it('gives an empty result at once without an active source', () => {
    let { airspace, inspection } = setup();
    airspace.current = {
      generation: 1,
      sources: [{ type: 'disabled', sourceName: 'airspace.txt' }],
    };
    airspace.initialized = true;
    flushSync();

    expect(inspection.airspaces).toEqual({ type: 'ready', items: [] });
  });

  it('queries after the airspace source finishes loading', async () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0'), airspaceHit('1:0:1', OTHER_POSITION)];
    map.sources.set('airspace', false);
    activateAirspace(airspace);
    map.fire('render');
    expect(inspection.airspaces).toEqual({ type: 'loading' });

    map.sources.set('airspace', true);
    map.fire('render');
    await expect.poll(() => inspection.airspaces).toEqual(ready('1:0:0'));
  });

  it('keeps only hits of the current catalog generation', async () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0'), airspaceHit('2:0:0'), airspaceHit('12:0:0')];
    activateAirspace(airspace, 2);

    await expect.poll(() => inspection.airspaces).toEqual(ready('2:0:0'));
  });

  it('queries again when the airspace source data changes', async () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0')];
    activateAirspace(airspace);

    map.sources.set('airspace', false);
    map.fire('sourcedata', { sourceId: 'airspace', sourceDataType: 'content' });
    expect(inspection.airspaces).toEqual({ type: 'loading' });

    map.sources.set('airspace', true);
    map.hits = [airspaceHit('1:0:1')];
    map.fire('render');
    await expect.poll(() => inspection.airspaces).toEqual(ready('1:0:1'));
  });

  it('keeps the result when the airspace source loads tiles without new data', async () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0')];
    activateAirspace(airspace);
    await expect.poll(() => inspection.airspaces).toEqual(ready('1:0:0'));

    // A camera move takes the position off the screen and loads new tiles.
    map.hits = [];
    map.sources.set('airspace', false);
    map.fire('sourcedata', { sourceId: 'airspace' });
    map.sources.set('airspace', true);
    map.fire('sourcedata', { sourceId: 'airspace', sourceDataType: 'idle' });
    map.fire('render');
    expect(inspection.airspaces).toEqual(ready('1:0:0'));
  });

  it('gives an empty result for an airspace source error', () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.sources.set('airspace', false);
    activateAirspace(airspace);

    map.fire('error', { sourceId: 'terrain' });
    expect(inspection.airspaces).toEqual({ type: 'loading' });

    map.fire('error', { sourceId: 'airspace' });
    expect(inspection.airspaces).toEqual({ type: 'ready', items: [] });
  });

  it('queries again for a new catalog generation', async () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0'), airspaceHit('2:0:0')];
    activateAirspace(airspace, 1);

    map.sources.set('airspace', false);
    activateAirspace(airspace, 2);
    expect(inspection.airspaces).toEqual({ type: 'loading' });

    map.sources.set('airspace', true);
    map.fire('render');
    await expect.poll(() => inspection.airspaces).toEqual(ready('2:0:0'));
  });

  it('keeps loading until the full features load', async () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:1'), airspaceHit('1:0:0'), airspaceHit('1:0:1')];
    let load = Promise.withResolvers<FeatureCollection>();
    map.airspaceData = load.promise;
    activateAirspace(airspace);
    expect(inspection.airspaces).toEqual({ type: 'loading' });

    load.resolve(AIRSPACE_DATA);
    await expect.poll(() => inspection.airspaces).toEqual(ready('1:0:1', '1:0:0'));
  });

  it('ignores features that load after the source data changes', async () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0')];
    let load = Promise.withResolvers<FeatureCollection>();
    map.airspaceData = load.promise;
    activateAirspace(airspace);

    map.sources.set('airspace', false);
    map.fire('sourcedata', { sourceId: 'airspace', sourceDataType: 'content' });
    load.resolve(AIRSPACE_DATA);
    await load.promise;
    flushSync();
    expect(inspection.airspaces).toEqual({ type: 'loading' });
  });

  it('gives an empty result and a warning when the features do not load', async () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0')];
    let error = new Error('Invalid GeoJSON');
    map.airspaceData = Promise.reject(error);
    let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    try {
      activateAirspace(airspace);

      await expect.poll(() => inspection.airspaces).toEqual({ type: 'ready', items: [] });
      expect(warn).toHaveBeenCalledExactlyOnceWith('Failed to load the inspected airspaces', error);
    } finally {
      warn.mockRestore();
    }
  });

  function sortedAirspaceIds(inspection: MapInspection) {
    return inspection.airspaces.type === 'ready'
      ? inspection.airspaces.items.map((item) => item.properties.id)
      : null;
  }

  function setupLowerLimits() {
    let context = setup();
    context.map.addSource('airspace', 'airspace-hit');
    let limits = {
      '1:0:0': { referenceDatum: 2, unit: 6, value: 65 },
      '1:0:1': { referenceDatum: 1, unit: 1, value: 1000 },
      '1:0:2': { referenceDatum: 0, unit: 0, value: 500 },
      '1:0:3': { referenceDatum: 0, unit: 0, value: 0 },
      '1:0:4': { referenceDatum: 1, unit: 0, value: 500 },
    };
    let features = Object.entries(limits).map(([id, lowerLimit]) => ({
      ...airspaceFeature(id),
      properties: { ...airspaceFeature(id).properties, lowerLimit },
    }));
    context.map.airspaceData = Promise.resolve({ type: 'FeatureCollection', features });
    context.map.hits = Object.keys(limits).map((id) => airspaceHit(id));
    return context;
  }

  it('sorts the airspaces by lower limit and keeps the hit order for equal limits', async () => {
    let { airspace, inspection } = setupLowerLimits();
    activateAirspace(airspace);

    await expect
      .poll(() => sortedAirspaceIds(inspection))
      .toEqual(['1:0:3', '1:0:1', '1:0:2', '1:0:4', '1:0:0']);
  });

  it('counts AGL lower limits from the terrain elevation at the position', async () => {
    let { airspace, inputs, inspection } = setupLowerLimits();
    inputs.ground = { elevation: 400 };
    activateAirspace(airspace);

    await expect
      .poll(() => sortedAirspaceIds(inspection))
      .toEqual(['1:0:1', '1:0:3', '1:0:4', '1:0:2', '1:0:0']);
  });

  it('waits for the terrain elevation before it shows the airspaces', async () => {
    let { airspace, inputs, inspection } = setupLowerLimits();
    inputs.ground = undefined;
    activateAirspace(airspace);
    flushSync();
    await new Promise((resolve) => setTimeout(resolve));
    expect(inspection.airspaces).toEqual({ type: 'loading' });

    inputs.ground = { elevation: 400 };
    flushSync();
    await expect
      .poll(() => sortedAirspaceIds(inspection))
      .toEqual(['1:0:1', '1:0:3', '1:0:4', '1:0:2', '1:0:0']);

    // A new inspection with the same elevation keeps the result.
    let result = inspection.airspaces;
    inputs.ground = { elevation: 400 };
    flushSync();
    expect(inspection.airspaces).toBe(result);
  });

  it('queries again for a new position and stops listening to the old one', async () => {
    let { map, airspace, inputs, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0'), airspaceHit('1:0:1', OTHER_POSITION)];
    activateAirspace(airspace);

    inputs.position = OTHER_POSITION;
    flushSync();
    await expect.poll(() => inspection.airspaces).toEqual(ready('1:0:1'));
    expect(map.listeners.get('sourcedata')?.size).toBe(1);
    expect(map.listeners.get('render')?.size).toBe(1);
  });
});

function waypointHit(id: string, name = id, position = POSITION): Hit {
  return {
    layer: 'waypoint-hit',
    position,
    feature: {
      geometry: {
        type: 'Point',
        coordinates: [position.longitudeDegrees, position.latitudeDegrees],
      },
      properties: { id, name },
    },
  };
}

function landableHit(id: string, kind: number): Hit {
  let hit = waypointHit(id);
  hit.feature.properties = { id, kind };
  return hit;
}

function waypointItem(id: string, name = id, position = POSITION) {
  return {
    type: 'Feature',
    geometry: { type: 'Point', coordinates: [position.longitudeDegrees, position.latitudeDegrees] },
    properties: { id, name },
  };
}

function activateWaypoints(waypoints: WaypointsStore, generation = 1) {
  waypoints.current = {
    generation,
    sources: [{ type: 'active', sourceName: 'waypoints.cup', waypointCount: 1, warnings: [] }],
  };
  waypoints.initialized = true;
  flushSync();
}

describe('waypoints', () => {
  it('waits for the waypoint store and the map', () => {
    let { map, waypoints, mapState, inputs, inspection } = setup();
    map.addSource('waypoints', 'waypoint-hit');
    map.hits = [waypointHit('a:0')];
    mapState.waypointSourceStatus = 'ready';
    inputs.map = undefined;
    activateWaypoints(waypoints);
    expect(inspection.waypoints).toEqual({ type: 'loading' });

    inputs.map = map;
    flushSync();
    expect(inspection.waypoints).toEqual({ type: 'ready', items: [waypointItem('a:0')] });
  });

  it('gives an empty result at once without an active source', () => {
    let { waypoints, inspection } = setup();
    waypoints.current = {
      generation: 1,
      sources: [{ type: 'disabled', sourceName: 'waypoints.cup' }],
    };
    waypoints.initialized = true;
    flushSync();

    expect(inspection.waypoints).toEqual({ type: 'ready', items: [] });
  });

  it('reports a failed waypoint source', () => {
    let { waypoints, mapState, inspection } = setup();
    activateWaypoints(waypoints);
    mapState.waypointSourceStatus = 'failed';
    flushSync();

    expect(inspection.waypoints).toEqual({ type: 'failed' });
  });

  it('queries once when the source is ready and keeps the result when the map moves', () => {
    let { map, waypoints, mapState, inspection } = setup();
    map.addSource('waypoints', 'waypoint-hit');
    map.hits = [waypointHit('a:0'), waypointHit('a:1', 'other', OTHER_POSITION)];
    activateWaypoints(waypoints);
    expect(inspection.waypoints).toEqual({ type: 'loading' });

    mapState.waypointSourceStatus = 'ready';
    flushSync();
    expect(inspection.waypoints).toEqual({ type: 'ready', items: [waypointItem('a:0')] });

    map.hits = [waypointHit('a:2')];
    map.fire('render');
    expect(inspection.waypoints).toEqual({ type: 'ready', items: [waypointItem('a:0')] });
  });

  it('keeps one result for each waypoint', () => {
    let { map, waypoints, mapState, inspection } = setup();
    map.addSource('waypoints', 'waypoint-hit');
    map.hits = [waypointHit('a:0'), waypointHit('a:1'), waypointHit('a:0', 'duplicate')];
    mapState.waypointSourceStatus = 'ready';
    activateWaypoints(waypoints);

    expect(inspection.waypoints).toEqual({
      type: 'ready',
      items: [waypointItem('a:0', 'duplicate'), waypointItem('a:1')],
    });
  });

  it('waits for the source and its hit layer', () => {
    let { map, waypoints, mapState, inspection } = setup();
    map.hits = [waypointHit('a:0')];
    mapState.waypointSourceStatus = 'ready';
    activateWaypoints(waypoints);
    expect(inspection.waypoints).toEqual({ type: 'loading' });

    map.addSource('waypoints', 'waypoint-hit');
    map.fire('render');
    expect(inspection.waypoints).toEqual({ type: 'ready', items: [waypointItem('a:0')] });
  });

  it('lists landable waypoints first and keeps the hit order in each group', () => {
    let { map, waypoints, mapState, inspection } = setup();
    map.addSource('waypoints', 'waypoint-hit');
    map.hits = [
      landableHit('pass', WAYPOINT_KIND.MOUNTAIN_PASS),
      landableHit('field', WAYPOINT_KIND.OUTLANDING),
      landableHit('top', WAYPOINT_KIND.MOUNTAIN_TOP),
      landableHit('airfield', WAYPOINT_KIND.GLIDING_AIRFIELD),
    ];
    mapState.waypointSourceStatus = 'ready';
    activateWaypoints(waypoints);

    let result = inspection.waypoints;
    expect(result.type === 'ready' && result.items.map((item) => item.properties.id)).toEqual([
      'field',
      'airfield',
      'pass',
      'top',
    ]);
  });

  it('queries again for a new waypoint generation', () => {
    let { map, waypoints, mapState, inspection } = setup();
    map.addSource('waypoints', 'waypoint-hit');
    map.hits = [waypointHit('a:0')];
    mapState.waypointSourceStatus = 'ready';
    activateWaypoints(waypoints, 1);

    map.sources.set('waypoints', false);
    activateWaypoints(waypoints, 2);
    expect(inspection.waypoints).toEqual({ type: 'loading' });

    map.sources.set('waypoints', true);
    map.hits = [waypointHit('b:0')];
    map.fire('render');
    expect(inspection.waypoints).toEqual({ type: 'ready', items: [waypointItem('b:0')] });
  });
});

function trafficHit(id: string, position = POSITION): Hit {
  return { layer: 'traffic-hit', position, feature: { id } };
}

function sendSnapshot(traffic: TrafficStore, targets: PublishedTrafficTarget[]) {
  traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: targets } });
  flushSync();
}

function trafficSummary(inspection: MapInspection) {
  let result = inspection.traffic;
  if (result.type === 'loading') return result;
  return result.items.map(({ id, target, available }) => ({
    id,
    altitude: target?.altitudeMslMeters ?? null,
    available,
  }));
}

describe('traffic', () => {
  it('waits for the traffic store and the map', () => {
    let { map, traffic, inputs, inspection } = setup();
    map.addSource('traffic', 'traffic-hit');
    map.hits = [trafficHit('flarm:000001')];
    inputs.map = undefined;
    sendSnapshot(traffic, [trafficTarget('flarm:000001')]);
    expect(inspection.traffic).toEqual({ type: 'loading' });

    inputs.map = map;
    flushSync();
    expect(inspection.traffic).toEqual({ type: 'loading' });
    expect(map.repaints).toBe(1);

    map.fire('render');
    expect(trafficSummary(inspection)).toEqual([
      { id: 'flarm:000001', altitude: 200, available: true },
    ]);
  });

  it('keeps the hit sequence, duplicates, and missing IDs', () => {
    let { map, traffic, inspection } = setup();
    map.addSource('traffic', 'traffic-hit');
    map.hits = ['flarm:000002', 'flarm:000001', 'flarm:000002', 'flarm:000003'].map((id) =>
      trafficHit(id),
    );
    sendSnapshot(traffic, [trafficTarget('flarm:000001'), trafficTarget('flarm:000002')]);
    map.fire('render');

    expect(trafficSummary(inspection)).toEqual([
      { id: 'flarm:000002', altitude: 200, available: true },
      { id: 'flarm:000001', altitude: 200, available: true },
      { id: 'flarm:000002', altitude: 200, available: true },
      { id: 'flarm:000003', altitude: null, available: false },
    ]);
  });

  it('captures the targets after the map shows the first traffic update', () => {
    let { map, traffic, inspection } = setup();
    map.addSource('traffic', 'traffic-hit');
    sendSnapshot(traffic, [trafficTarget('flarm:000001')]);
    map.sources.set('traffic', false);
    expect(inspection.traffic).toEqual({ type: 'loading' });
    expect(map.repaints).toBe(1);

    map.fire('render');
    expect(inspection.traffic).toEqual({ type: 'loading' });

    map.sources.set('traffic', true);
    map.hits = [trafficHit('flarm:000001'), trafficHit('flarm:000002', OTHER_POSITION)];
    map.fire('render');
    expect(trafficSummary(inspection)).toEqual([
      { id: 'flarm:000001', altitude: 200, available: true },
    ]);
  });

  it('waits for the traffic hit layer', () => {
    let { map, traffic, inspection } = setup();
    map.hits = [trafficHit('flarm:000001')];
    sendSnapshot(traffic, [trafficTarget('flarm:000001')]);
    map.fire('render');
    expect(inspection.traffic).toEqual({ type: 'loading' });

    map.addSource('traffic', 'traffic-hit');
    map.fire('render');
    expect(trafficSummary(inspection)).toEqual([
      { id: 'flarm:000001', altitude: 200, available: true },
    ]);
  });

  it('updates, retains, and recovers the captured targets without adding targets', () => {
    let { map, traffic, inspection } = setup();
    map.addSource('traffic', 'traffic-hit');
    map.hits = [trafficHit('flarm:000001'), trafficHit('flarm:000002')];
    sendSnapshot(traffic, [trafficTarget('flarm:000001'), trafficTarget('flarm:000002')]);
    map.fire('render');

    map.hits.push(trafficHit('flarm:000003'));
    sendSnapshot(traffic, [
      trafficTarget('flarm:000001', { altitudeMslMeters: 300 }),
      trafficTarget('flarm:000003'),
    ]);
    map.fire('render');
    expect(trafficSummary(inspection)).toEqual([
      { id: 'flarm:000001', altitude: 300, available: true },
      { id: 'flarm:000002', altitude: 200, available: false },
    ]);

    traffic.apply({
      topic: 'traffic',
      value: {
        type: 'delta',
        value: {
          upserts: [trafficTarget('flarm:000002', { altitudeMslMeters: 400 })],
          removed: [],
        },
      },
    });
    flushSync();
    expect(trafficSummary(inspection)).toEqual([
      { id: 'flarm:000001', altitude: 300, available: true },
      { id: 'flarm:000002', altitude: 400, available: true },
    ]);
  });

  it('captures the targets again for a new position', () => {
    let { map, traffic, inputs, inspection } = setup();
    map.addSource('traffic', 'traffic-hit');
    map.hits = [trafficHit('flarm:000001'), trafficHit('flarm:000002', OTHER_POSITION)];
    sendSnapshot(traffic, [trafficTarget('flarm:000001'), trafficTarget('flarm:000002')]);
    map.fire('render');

    inputs.position = OTHER_POSITION;
    flushSync();
    map.fire('render');
    expect(trafficSummary(inspection)).toEqual([
      { id: 'flarm:000002', altitude: 200, available: true },
    ]);
  });
});
