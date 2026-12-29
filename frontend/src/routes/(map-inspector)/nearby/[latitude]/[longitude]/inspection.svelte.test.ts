import type { AirspaceFeature, AirspaceLimit } from '#lib/airspace.js';
import type { NearbyFeatures, UpdraftClient } from '#lib/client/index.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { flushSync } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { FakeClient } from '#lib/client/fake.js';
import { engineRunFixture } from '#lib/engine-run.fixture.js';
import { AirspaceStore } from '#lib/stores/airspace.svelte.js';
import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { TrailStore } from '#lib/stores/trail.svelte.js';
import { WaypointsStore } from '#lib/stores/waypoints.svelte.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import { trailSampleFixture } from '#lib/trail.fixture.js';
import { WAYPOINT_KIND } from '#lib/waypoints.js';
import { MapInspection } from './inspection.svelte';

const POSITION: LatLon = { latitudeDegrees: 50.823, longitudeDegrees: 6.186 };
const OTHER_POSITION: LatLon = { latitudeDegrees: 50.84, longitudeDegrees: 6.19 };
const WAYPOINT_RADIUS_METERS = 800;
const TRAFFIC_RADIUS_METERS = 1000;
const ENGINE_RUN_RADIUS_METERS = 100;
const METERS_PER_DEGREE = 111_195;
const LOADING = { type: 'loading' };

let dispose: (() => void) | undefined;
afterEach(() => dispose?.());

function setup() {
  let airspace = new AirspaceStore();
  let waypoints = new WaypointsStore();
  let traffic = new TrafficStore();
  let client = new FakeClient();
  let trail = new TrailStore(client);
  /** The searches in call order, which the tests answer. */
  let searches: PromiseWithResolvers<NearbyFeatures>[] = [];
  let nearbyFeatures = vi
    .spyOn(client as UpdraftClient, 'nearbyFeatures')
    .mockImplementation(() => {
      let search = Promise.withResolvers<NearbyFeatures>();
      searches.push(search);
      return search.promise;
    });
  let inputs = $state<{
    position: LatLon | null;
    waypointRadius: number | undefined;
    trafficRadius: number | undefined;
    engineRunRadius: number | undefined;
    /** The position inspection, like the route page passes it. */
    ground: { elevation: number | null } | undefined;
    modeNumber: number;
  }>({
    position: POSITION,
    waypointRadius: WAYPOINT_RADIUS_METERS,
    trafficRadius: TRAFFIC_RADIUS_METERS,
    engineRunRadius: ENGINE_RUN_RADIUS_METERS,
    ground: { elevation: null },
    modeNumber: 1,
  });
  let inspection!: MapInspection;
  dispose = $effect.root(() => {
    inspection = new MapInspection({
      client,
      position: () => inputs.position,
      waypointRadiusMeters: () => inputs.waypointRadius,
      trafficRadiusMeters: () => inputs.trafficRadius,
      engineRunRadiusMeters: () => inputs.engineRunRadius,
      groundElevation: () => inputs.ground?.elevation,
      modeNumber: () => inputs.modeNumber,
      airspace,
      waypoints,
      traffic,
      trail,
    });
  });
  flushSync();
  return { airspace, waypoints, traffic, trail, inputs, inspection, nearbyFeatures, searches };
}

/** Sets up an inspection that waits for the result of its first search. */
function setupSearch() {
  let context = setup();
  setGeneration(context.airspace, 1);
  setGeneration(context.waypoints, 1);
  return context;
}

function setGeneration(store: AirspaceStore | WaypointsStore, generation: number) {
  store.current = { generation, sources: [] };
  store.initialized = true;
  flushSync();
}

async function answer(
  search: PromiseWithResolvers<NearbyFeatures>,
  features: Partial<NearbyFeatures>,
) {
  search.resolve({ airspaces: [], waypoints: [], ...features });
  await search.promise;
  flushSync();
}

function airspaceFeature(
  id: string,
  lowerLimit: AirspaceLimit = { unlimited: true },
  upperLimit: AirspaceLimit = { unlimited: true },
): AirspaceFeature {
  return {
    type: 'Feature',
    id,
    geometry: { type: 'Polygon', coordinates: [] },
    properties: { id, sourceName: 'airspace.txt', type: 0, icaoClass: 8, lowerLimit, upperLimit },
  };
}

function waypointFeature(id: string, kind: number = WAYPOINT_KIND.WAYPOINT): WaypointFeature {
  return {
    type: 'Feature',
    id,
    geometry: { type: 'Point', coordinates: [6.186, 50.823] },
    properties: {
      id,
      sourceName: 'waypoints.cup',
      name: id,
      kind,
      elevationMeters: 0,
      frequency: '',
      notes: '',
    },
  };
}

function ids(result: MapInspection['airspaces'] | MapInspection['waypoints']) {
  return result.type === 'ready' ? result.items.map((item) => item.properties.id) : result.type;
}

describe('search', () => {
  it('waits for the stores and the radius', () => {
    let { airspace, waypoints, inputs, inspection, nearbyFeatures } = setup();
    inputs.waypointRadius = undefined;
    setGeneration(airspace, 1);
    setGeneration(waypoints, 1);
    expect(nearbyFeatures).not.toHaveBeenCalled();
    expect(inspection.airspaces).toEqual(LOADING);
    expect(inspection.waypoints).toEqual(LOADING);

    inputs.waypointRadius = WAYPOINT_RADIUS_METERS;
    flushSync();
    expect(nearbyFeatures).toHaveBeenCalledExactlyOnceWith(POSITION, WAYPOINT_RADIUS_METERS);
  });

  it('does not search without a position', () => {
    let { airspace, waypoints, inputs, nearbyFeatures } = setup();
    inputs.position = null;
    setGeneration(airspace, 1);
    setGeneration(waypoints, 1);
    expect(nearbyFeatures).not.toHaveBeenCalled();
  });

  it('searches again for a new position and ignores the old result', async () => {
    let { inputs, inspection, nearbyFeatures, searches } = setupSearch();
    inputs.position = OTHER_POSITION;
    flushSync();
    expect(nearbyFeatures).toHaveBeenLastCalledWith(OTHER_POSITION, WAYPOINT_RADIUS_METERS);

    await answer(searches[0], { waypoints: [waypointFeature('old')] });
    expect(inspection.waypoints).toEqual(LOADING);

    await answer(searches[1], { waypoints: [waypointFeature('new')] });
    expect(ids(inspection.waypoints)).toEqual(['new']);
  });

  it.each(['airspace', 'waypoints'] as const)(
    'searches again for a new generation of the %s catalog',
    async (store) => {
      let context = setupSearch();
      let { inspection, searches } = context;
      await answer(searches[0], { airspaces: [airspaceFeature('1:0:0')] });
      expect(ids(inspection.airspaces)).toEqual(['1:0:0']);

      setGeneration(context[store], 2);
      expect(inspection.airspaces).toEqual(LOADING);
      await answer(searches[1], { airspaces: [airspaceFeature('2:0:0')] });
      expect(ids(inspection.airspaces)).toEqual(['2:0:0']);
    },
  );

  it('reports a failed search as failed waypoints without airspaces', async () => {
    let { inspection, searches } = setupSearch();
    let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    try {
      searches[0].reject('stopped');
      await expect.poll(() => inspection.waypoints).toEqual({ type: 'failed' });
      expect(inspection.airspaces).toEqual({ type: 'ready', items: [] });
      expect(warn).toHaveBeenCalledExactlyOnceWith('Failed to find the nearby features', 'stopped');
    } finally {
      warn.mockRestore();
    }
  });
});

describe('airspaces', () => {
  let lowerLimits = [
    airspaceFeature('FL 65', { referenceDatum: 2, unit: 6, value: 65 }),
    airspaceFeature('1000 ft MSL', { referenceDatum: 1, unit: 1, value: 1000 }),
    airspaceFeature('500 m AGL', { referenceDatum: 0, unit: 0, value: 500 }),
    airspaceFeature('GND', { referenceDatum: 0, unit: 0, value: 0 }),
    airspaceFeature('600 m MSL', { referenceDatum: 1, unit: 0, value: 600 }),
  ];

  it('sorts by lower limit', async () => {
    let { inspection, searches } = setupSearch();
    await answer(searches[0], { airspaces: lowerLimits });
    expect(ids(inspection.airspaces)).toEqual([
      'GND',
      '1000 ft MSL',
      '500 m AGL',
      '600 m MSL',
      'FL 65',
    ]);
  });

  it('sorts equal lower limits by upper limit and then keeps the catalog order', async () => {
    let { inspection, searches } = setupSearch();
    let ground: AirspaceLimit = { referenceDatum: 0, unit: 0, value: 0 };
    let airspaces = [
      airspaceFeature('unlimited 1', ground),
      airspaceFeature('unlimited 2', ground),
      airspaceFeature('FL 100', ground, { referenceDatum: 2, unit: 6, value: 100 }),
      airspaceFeature('FL 65', ground, { referenceDatum: 2, unit: 6, value: 65 }),
    ];
    await answer(searches[0], { airspaces });
    expect(ids(inspection.airspaces)).toEqual(['FL 65', 'FL 100', 'unlimited 1', 'unlimited 2']);
  });

  it('waits for the terrain elevation and counts AGL limits from it', async () => {
    let { inputs, inspection, searches, nearbyFeatures } = setupSearch();
    inputs.ground = undefined;
    await answer(searches[0], { airspaces: lowerLimits });
    expect(inspection.airspaces).toEqual(LOADING);

    inputs.ground = { elevation: 400 };
    flushSync();
    expect(ids(inspection.airspaces)).toEqual([
      '1000 ft MSL',
      'GND',
      '600 m MSL',
      '500 m AGL',
      'FL 65',
    ]);

    // A new inspection with the same elevation keeps the result.
    let result = inspection.airspaces;
    inputs.ground = { elevation: 400 };
    flushSync();
    expect(inspection.airspaces).toBe(result);
    expect(nearbyFeatures).toHaveBeenCalledOnce();
  });
});

describe('waypoints', () => {
  it('lists landable waypoints first and keeps the distance order in each group', async () => {
    let { inspection, searches } = setupSearch();
    let waypoints = [
      waypointFeature('pass', WAYPOINT_KIND.MOUNTAIN_PASS),
      waypointFeature('field', WAYPOINT_KIND.OUTLANDING),
      waypointFeature('top', WAYPOINT_KIND.MOUNTAIN_TOP),
      waypointFeature('airfield', WAYPOINT_KIND.GLIDING_AIRFIELD),
    ];
    await answer(searches[0], { waypoints });
    expect(ids(inspection.waypoints)).toEqual(['field', 'airfield', 'pass', 'top']);
  });
});

/** Returns a target that is `northMeters` north of the position. */
function targetAt(id: string, northMeters = 0, { latitudeDegrees, longitudeDegrees } = POSITION) {
  latitudeDegrees += northMeters / METERS_PER_DEGREE;
  return trafficTarget(id, { position: { latitudeDegrees, longitudeDegrees } });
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
    altitude: target.altitudeMslMeters,
    available,
  }));
}

describe('traffic', () => {
  it('waits for the traffic store and the radius', () => {
    let { traffic, inputs, inspection } = setup();
    expect(inspection.traffic).toEqual(LOADING);

    inputs.trafficRadius = undefined;
    sendSnapshot(traffic, [targetAt('000001')]);
    expect(inspection.traffic).toEqual(LOADING);

    inputs.trafficRadius = TRAFFIC_RADIUS_METERS;
    flushSync();
    expect(trafficSummary(inspection)).toEqual([{ id: '000001', altitude: 200, available: true }]);
  });

  it('captures the targets inside the hit radius, with the last received target first', () => {
    let { traffic, inspection } = setup();
    sendSnapshot(traffic, [
      targetAt('000001', 990),
      targetAt('000002', 1010),
      targetAt('000003', -990),
      targetAt('000004', -1010),
    ]);

    expect(trafficSummary(inspection)).toEqual([
      { id: '000003', altitude: 200, available: true },
      { id: '000001', altitude: 200, available: true },
    ]);
  });

  it('updates, retains, and recovers the captured targets without adding targets', () => {
    let { traffic, inspection } = setup();
    sendSnapshot(traffic, [targetAt('000002'), targetAt('000001')]);

    sendSnapshot(traffic, [{ ...targetAt('000001'), altitudeMslMeters: 300 }, targetAt('000003')]);
    expect(trafficSummary(inspection)).toEqual([
      { id: '000001', altitude: 300, available: true },
      { id: '000002', altitude: 200, available: false },
    ]);

    traffic.apply({
      topic: 'traffic',
      value: {
        type: 'delta',
        value: {
          upserts: [{ ...targetAt('000002'), altitudeMslMeters: 400 }],
          removed: [],
        },
      },
    });
    flushSync();
    expect(trafficSummary(inspection)).toEqual([
      { id: '000001', altitude: 300, available: true },
      { id: '000002', altitude: 400, available: true },
    ]);
  });

  it('captures the targets again when a replay ends', () => {
    let { traffic, inputs, inspection } = setup();
    sendSnapshot(traffic, [targetAt('000001')]);

    sendSnapshot(traffic, [targetAt('000002')]);
    inputs.modeNumber += 1;
    flushSync();
    expect(trafficSummary(inspection)).toEqual([{ id: '000002', altitude: 200, available: true }]);
  });

  it('captures the targets again for a new position', () => {
    let { traffic, inputs, inspection } = setup();
    sendSnapshot(traffic, [targetAt('000001'), targetAt('000002', 0, OTHER_POSITION)]);

    inputs.position = OTHER_POSITION;
    flushSync();
    expect(trafficSummary(inspection)).toEqual([{ id: '000002', altitude: 200, available: true }]);
  });
});

describe('MapInspection engine runs', () => {
  /** Shows a trail with one sample at `POSITION` for each time. */
  async function showTrail(trail: TrailStore, times: number[]) {
    for (let unixMilliseconds of times) {
      let sample = trailSampleFixture({ unixMilliseconds, position: POSITION });
      let value = {
        recordingStart: 0,
        sample,
        maxAltitudeMslMeters: null,
        maxAltitudeAglMeters: null,
      };
      trail.apply({ topic: 'trail', value });
    }
    await vi.waitFor(() => expect(trail.segments.featureCollection().features).not.toEqual([]));
  }

  function setRuns(trail: TrailStore, runs: TrailEngineRun[]) {
    trail.apply({ topic: 'trailEngineRuns', value: runs });
    flushSync();
  }

  it('keeps the found engine runs and updates them', async () => {
    let { inputs, inspection, trail } = setup();
    await showTrail(trail, [0, 1_000, 2_000, 3_000]);
    let running = engineRunFixture(1_000, null);
    setRuns(trail, [running]);
    // The selection was before the engine run.
    expect(inspection.engineRuns).toEqual([]);

    inputs.position = { ...POSITION };
    flushSync();
    expect(inspection.engineRuns).toEqual([running]);

    let stopped = engineRunFixture(1_000, 2_000);
    setRuns(trail, [stopped]);
    expect(inspection.engineRuns).toEqual([stopped]);

    // A seek and the end of a replay can remove a run.
    setRuns(trail, []);
    expect(inspection.engineRuns).toEqual([]);
  });

  it('finds only the engine runs within the radius around the position', async () => {
    let { inputs, inspection, trail } = setup();
    await showTrail(trail, [0, 1_000, 2_000]);
    let run = engineRunFixture(1_000, null);
    setRuns(trail, [run]);
    inputs.position = { ...POSITION };
    flushSync();
    expect(inspection.engineRuns).toEqual([run]);

    inputs.engineRunRadius = undefined;
    flushSync();
    expect(inspection.engineRuns).toEqual([]);

    inputs.engineRunRadius = ENGINE_RUN_RADIUS_METERS;
    inputs.position = OTHER_POSITION;
    flushSync();
    expect(inspection.engineRuns).toEqual([]);
  });
});
