import type { LngLatLike, MapGeoJSONFeature, Map as MapLibreMap } from 'maplibre-gl';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { flushSync } from 'svelte';
import { afterEach, describe, expect, it } from 'vitest';

import { MapState } from '#lib/map-state.svelte.js';
import { AirspaceStore } from '#lib/stores/airspace.svelte.js';
import { WaypointsStore } from '#lib/stores/waypoints.svelte.js';
import { MapInspection } from './inspection.svelte';

const POSITION: LatLon = { latitudeDegrees: 50.823, longitudeDegrees: 6.186 };
const OTHER_POSITION: LatLon = { latitudeDegrees: 50.83, longitudeDegrees: 6.19 };

type Listener = (event: object) => void;
type Hit = { layer: string; position: LatLon; feature: Partial<MapGeoJSONFeature> };

/** Implements the part of the MapLibre map that the inspection uses. */
class FakeMap {
  listeners = new Map<string, Set<Listener>>();
  styleLoaded = true;
  /** The loaded state of each source on the map. */
  sources = new Map<string, boolean>();
  layers = new Set<string>();
  hits: Hit[] = [];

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

  isStyleLoaded() {
    return this.styleLoaded;
  }

  getSource(id: string) {
    return this.sources.has(id) ? {} : undefined;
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
  let inputs = $state<{ map: FakeMap | undefined; position: LatLon | null }>({
    map,
    position: POSITION,
  });
  let inspection!: MapInspection;
  dispose = $effect.root(() => {
    inspection = new MapInspection({
      map: () => inputs.map as unknown as MapLibreMap | undefined,
      position: () => inputs.position,
      airspace,
      waypoints,
      waypointSourceStatus: () => mapState.waypointSourceStatus,
    });
  });
  flushSync();
  return { map, airspace, waypoints, mapState, inputs, inspection };
}

function airspaceHit(id: string, position = POSITION): Hit {
  return { layer: 'airspace-hit', position, feature: { id, properties: { id } } };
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
  it('waits for the airspace store and the map', () => {
    let { map, airspace, inputs, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0')];
    inputs.map = undefined;
    activateAirspace(airspace);
    expect(inspection.airspaces).toEqual({ type: 'loading' });

    inputs.map = map;
    flushSync();
    expect(inspection.airspaces).toEqual({ type: 'ready', items: [{ id: '1:0:0' }] });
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

  it('queries after the last source finishes loading', () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0'), airspaceHit('1:0:1', OTHER_POSITION)];
    map.styleLoaded = false;
    activateAirspace(airspace);
    expect(inspection.airspaces).toEqual({ type: 'loading' });

    map.styleLoaded = true;
    map.fire('sourcedata', { sourceId: 'terrain' });
    expect(inspection.airspaces).toEqual({ type: 'ready', items: [{ id: '1:0:0' }] });
  });

  it('keeps only hits of the current catalog generation', () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0'), airspaceHit('2:0:0'), airspaceHit('12:0:0')];
    activateAirspace(airspace, 2);

    expect(inspection.airspaces).toEqual({ type: 'ready', items: [{ id: '2:0:0' }] });
  });

  it('queries again when the airspace source data changes', () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0')];
    activateAirspace(airspace);

    map.sources.set('airspace', false);
    map.fire('sourcedata', { sourceId: 'airspace' });
    expect(inspection.airspaces).toEqual({ type: 'loading' });

    map.sources.set('airspace', true);
    map.hits = [airspaceHit('1:0:1')];
    map.fire('sourcedata', { sourceId: 'airspace' });
    expect(inspection.airspaces).toEqual({ type: 'ready', items: [{ id: '1:0:1' }] });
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

  it('queries again for a new catalog generation', () => {
    let { map, airspace, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0'), airspaceHit('2:0:0')];
    activateAirspace(airspace, 1);

    map.sources.set('airspace', false);
    activateAirspace(airspace, 2);
    expect(inspection.airspaces).toEqual({ type: 'loading' });

    map.sources.set('airspace', true);
    map.fire('sourcedata', { sourceId: 'airspace' });
    expect(inspection.airspaces).toEqual({ type: 'ready', items: [{ id: '2:0:0' }] });
  });

  it('queries again for a new position and stops listening to the old one', () => {
    let { map, airspace, inputs, inspection } = setup();
    map.addSource('airspace', 'airspace-hit');
    map.hits = [airspaceHit('1:0:0'), airspaceHit('1:0:1', OTHER_POSITION)];
    activateAirspace(airspace);

    inputs.position = OTHER_POSITION;
    flushSync();
    expect(inspection.airspaces).toEqual({ type: 'ready', items: [{ id: '1:0:1' }] });
    expect(map.listeners.get('sourcedata')?.size).toBe(1);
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

  it('queries when the source is ready and again when the map is idle', () => {
    let { map, waypoints, mapState, inspection } = setup();
    map.addSource('waypoints', 'waypoint-hit');
    map.hits = [waypointHit('a:0'), waypointHit('a:1', 'other', OTHER_POSITION)];
    activateWaypoints(waypoints);
    expect(inspection.waypoints).toEqual({ type: 'loading' });

    mapState.waypointSourceStatus = 'ready';
    flushSync();
    expect(inspection.waypoints).toEqual({ type: 'ready', items: [waypointItem('a:0')] });

    map.hits = [waypointHit('a:0'), waypointHit('a:2')];
    map.fire('idle');
    expect(inspection.waypoints).toEqual({
      type: 'ready',
      items: [waypointItem('a:0'), waypointItem('a:2')],
    });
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
    map.fire('idle');
    expect(inspection.waypoints).toEqual({ type: 'ready', items: [waypointItem('a:0')] });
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
    map.fire('idle');
    expect(inspection.waypoints).toEqual({ type: 'ready', items: [waypointItem('b:0')] });
  });
});
