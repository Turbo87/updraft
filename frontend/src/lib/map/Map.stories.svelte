<script module lang="ts">
  import type { GeoJSONSource } from 'maplibre-gl';
  import type { ComponentProps } from 'svelte';

  import { expect, waitFor } from 'storybook/test';

  import { FakeClient } from '#lib/client/fake.js';
  import { waypointNavigation } from '#lib/flight-view/navigation.fixture.js';
  import { instrumentsFixture } from '#lib/instruments.fixture.js';
  import { MapState } from '#lib/map-state.svelte.js';
  import { settingsFixture } from '#lib/settings.fixture.js';
  import { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import { TrailStore } from '#lib/stores/trail.svelte.js';
  import { publishedTaskFixture } from '#lib/task/task.fixture.js';
  import { AAT_RULES, AAT_ZONES } from '#lib/task/zones.fixture.js';
  import { trafficRecord, trafficTarget } from '#lib/traffic.fixture.js';
  import preview from '../../../.storybook/preview';
  import { AIRSPACE_BROWSER_FIXTURE } from './airspace.fixture';
  import { arrivalFixture } from './arrival.fixture';
  import { MAP_WAIT_TIMEOUT } from './map.fixture';
  import Map from './Map.svelte';
  import { routeInFlight } from './route-in-flight';

  const arrivalMap = new MapState();
  const arrivalClient = new FakeClient();

  const instruments = instrumentsFixture({
    gps: {
      position: {
        latitudeDegrees: 50.823,
        longitudeDegrees: 6.186,
      },
      altitudeMeters: 190,
      groundSpeedMetersPerSecond: 30,
      trackDegrees: 45,
      turnRateDegreesPerSecond: null,
      fixTime: null,
      stale: false,
    },
  });

  const traffic = new TrafficStore();
  const testMapState = new MapState();
  traffic.apply({
    topic: 'traffic',
    value: {
      type: 'snapshot',
      value: [
        trafficTarget('000001', {
          position: { latitudeDegrees: 50.826, longitudeDegrees: 6.18 },
          altitudeMslMeters: 350,
          identity: { competitionId: 'AB' },
          climb: { average20s: 2.1, average30s: 2.1, normalizedEma: 2.1, smoothed20s: 2.1 },
          trackDegrees: 45,
        }),
        trafficTarget('000002', {
          position: { latitudeDegrees: 50.819, longitudeDegrees: 6.19 },
          altitudeMslMeters: 280,
          identity: { competitionId: 'XY' },
          climb: { average20s: -0.8, average30s: -0.8, normalizedEma: -0.8, smoothed20s: -0.8 },
          trafficType: 'paraglider',
          trackDegrees: 225,
          alarmLevel: 'important',
        }),
        trafficTarget('000003', {
          position: { latitudeDegrees: 50.83, longitudeDegrees: 6.2 },
          altitudeMslMeters: 420,
          trafficType: 'balloon',
          trackDegrees: 90,
          alarmLevel: 'low',
        }),
        trafficTarget('000004', {
          position: { latitudeDegrees: 50.814, longitudeDegrees: 6.176 },
          altitudeMslMeters: 230,
          trafficType: 'pistonAircraft',
          trackDegrees: null,
        }),
        trafficTarget('000005', {
          position: { latitudeDegrees: 50.835, longitudeDegrees: 6.17 },
          altitudeMslMeters: 510,
          trafficType: 'helicopter',
          trackDegrees: 135,
          alarmLevel: 'urgent',
        }),
        trafficTarget('000006', {
          position: { latitudeDegrees: 50.81, longitudeDegrees: 6.205 },
          altitudeMslMeters: null,
          trafficType: 'airship',
          trackDegrees: 315,
          stale: true,
        }),
        trafficTarget('000007', {
          position: { latitudeDegrees: 50.832, longitudeDegrees: 6.185 },
          identity: { competitionId: 'OLD' },
          stale: true,
          old: true,
          positionAgeSeconds: 750,
        }),
      ],
    },
  });

  const openTargetMapState = new MapState();
  openTargetMapState.selectedTraffic = traffic.current.get('000006');
  const buddiesMapState = new MapState();
  buddiesMapState.selectedTraffic = traffic.current.get('000006');

  /** Returns positions from their longitudes and latitudes. */
  const positions = (...places: [longitude: number, latitude: number][]) =>
    places.map(([longitudeDegrees, latitudeDegrees]) => ({ longitudeDegrees, latitudeDegrees }));

  const aatCenters = positions([6.186, 50.823], [6.9, 51.1], [6.7, 50.45], [6.186, 50.823]);
  const aat = publishedTaskFixture({
    points: aatCenters.map((position, id) => ({
      id,
      target: { type: 'mapPosition', ...position },
    })),
    rules: AAT_RULES,
    zones: AAT_ZONES,
    target: 1,
  });
  const aatPlaces = positions([6.186, 50.823], [6.95, 51.15], [6.75, 50.38], [6.186, 50.823]);
  const aatMapState = new MapState();
  aatMapState.zoom = 8;

  const { Story } = preview.meta({
    title: 'Map/Map',
    component: Map,
    args: {
      settings: settingsFixture(),
      trail: new TrailStore(new FakeClient()),
    },
    parameters: { layout: 'fullscreen' },
  });

  type Args = ComponentProps<typeof Map>;
</script>

{#snippet template(args: Args)}
  <div class="map-story">
    <Map {...args} />
  </div>
{/snippet}

<Story
  name="No position"
  args={{
    airspace: { generation: 0, sources: [] },
    instruments: instrumentsFixture(),
    mapState: new MapState(),
    traffic,
    testMode: true,
  }}
  {template}
/>
<Story
  name="Position"
  args={{
    airspace: { generation: 0, sources: [] },
    instruments,
    mapState: new MapState(),
    traffic,
    testMode: true,
  }}
  {template}
/>
<Story
  name="Open traffic target"
  args={{
    airspace: { generation: 0, sources: [] },
    instruments,
    mapState: openTargetMapState,
    traffic,
    testMode: true,
  }}
  {template}
/>
<Story
  name="Buddies"
  args={{
    airspace: { generation: 0, sources: [] },
    instruments,
    mapState: buddiesMapState,
    traffic,
    trafficRecords: {
      '000001': trafficRecord({ buddyColor: 'yellow' }),
      '000002': trafficRecord({ buddyColor: 'blue' }),
      '000006': trafficRecord({ buddyColor: 'red' }),
      '000007': trafficRecord({ buddyColor: 'pink' }),
    },
    testMode: true,
  }}
  {template}
/>
<Story
  name="Test mode"
  args={{
    airspace: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'browser-fixture.txt', airspaceCount: 2 }],
    },
    instruments,
    mapState: testMapState,
    traffic,
    testMode: true,
    testAirspaceData: AIRSPACE_BROWSER_FIXTURE,
  }}
  play={async () => {
    await waitFor(
      async () => {
        let map = testMapState.map;
        let data = await map?.getSource<GeoJSONSource>('traffic')?.getData();
        let featureCount = data && 'features' in data ? data.features.length : 0;

        expect(featureCount).toBe(7);
        expect(map?.getLayer('airspace-inner-band')).toBeDefined();
        expect(map?.getLayer('airspace-outline')).toBeDefined();
      },
      { timeout: MAP_WAIT_TIMEOUT },
    );
  }}
  {template}
/>

<Story
  name="Arrival heights"
  args={{
    client: arrivalClient,
    mapState: arrivalMap,
    traffic: new TrafficStore(),
    airspace: { generation: 0, sources: [] },
    instruments: instrumentsFixture(),
    testMode: true,
    testWaypointData: arrivalFixture,
    waypoints: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'fields.cup', waypointCount: 6, warnings: [] }],
    },
  }}
  play={async () => {
    await waitFor(() => expect(arrivalMap.map?.getLayer('waypoint-symbols')).toBeDefined(), {
      timeout: MAP_WAIT_TIMEOUT,
    });
    let url = `data:application/geo+json,${encodeURIComponent(JSON.stringify(arrivalFixture))}`;
    arrivalClient.emitArrivals({ generation: 1, url });
  }}
  {template}
/>

<Story
  name="AAT in flight"
  args={{
    airspace: { generation: 0, sources: [] },
    instruments,
    mapState: aatMapState,
    traffic: new TrafficStore(),
    taskPoints: aat.points,
    taskZones: aat.zones,
    nextTaskPointId: 1,
    routeInFlight: routeInFlight(aat, { route: aatPlaces, manualTargets: [1] }),
    navigation: {
      ...waypointNavigation('Area 1'),
      target: { type: 'task' },
      position: aatPlaces[1],
    },
    testMode: true,
  }}
  {template}
/>

<style>
  .map-story {
    width: 100%;
    height: 100vh;
  }
</style>
