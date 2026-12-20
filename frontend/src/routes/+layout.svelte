<script lang="ts">
  import '../app.css';
  import 'virtual:uno.css';

  import type { Snippet } from 'svelte';
  import type { AppContext } from '#lib/app-context.js';
  import type { DebugRecordingStatus } from '#lib/client/index.js';
  import type { Topic } from '#lib/protocol/generated/Topic.js';

  import { onMount, untrack } from 'svelte';
  import { beforeNavigate, goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { setAppContext } from '#lib/app-context.js';
  import favicon from '#lib/assets/favicon.svg';
  import { FakeClient } from '#lib/client/fake.js';
  import { TauriClient } from '#lib/client/tauri.js';
  import { closeTopmostLayer } from '#lib/close-on-back.svelte.js';
  import FlightBoundaryDialog from '#lib/flight-view/FlightBoundaryDialog.svelte';
  import FlightView from '#lib/flight-view/FlightView.svelte';
  import { applyLocaleSetting } from '#lib/i18n.svelte.js';
  import { MapState } from '#lib/map-state.svelte.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { setReplayContext } from '#lib/replay/replay-context.js';
  import ReplayOpeningDialog from '#lib/replay/ReplayOpeningDialog.svelte';
  import { AircraftStore } from '#lib/stores/aircraft.svelte.js';
  import { AirspaceStore } from '#lib/stores/airspace.svelte.js';
  import { BasemapsStore } from '#lib/stores/basemaps.svelte.js';
  import { DataActivation } from '#lib/stores/data-activation.svelte.js';
  import { EnrouteCatalogStore } from '#lib/stores/enroute-catalog.svelte.js';
  import { EnrouteDownloadsStore } from '#lib/stores/enroute-downloads.svelte.js';
  import { ExternalDevicesStore } from '#lib/stores/external-devices.svelte.js';
  import { FlightBoundaryQuestionStore } from '#lib/stores/flight-boundary-question.svelte.js';
  import { GlidePerformanceStore } from '#lib/stores/glide-performance.svelte.js';
  import { InstrumentsStore } from '#lib/stores/instruments.svelte.js';
  import { LoadStore } from '#lib/stores/load.svelte.js';
  import { NavigationStore } from '#lib/stores/navigation.svelte.js';
  import { PilotsStore } from '#lib/stores/pilots.svelte.js';
  import { QnhStore } from '#lib/stores/qnh.svelte.js';
  import { ReplayStore } from '#lib/stores/replay.svelte.js';
  import { SettingsStore } from '#lib/stores/settings.svelte.js';
  import { TerrainStore } from '#lib/stores/terrain.svelte.js';
  import { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import { TrailStore } from '#lib/stores/trail.svelte.js';
  import { WaypointsStore } from '#lib/stores/waypoints.svelte.js';

  type TestWindow = Window & {
    __updraftApp?: AppContext;
    __updraftFake?: FakeClient;
  };

  type Props = {
    children: Snippet;
  };

  let { children }: Props = $props();

  const externalDevices = new ExternalDevicesStore();
  const instruments = new InstrumentsStore();
  const airspace = new AirspaceStore();
  const basemaps = new BasemapsStore();
  const terrain = new TerrainStore();
  const enrouteCatalog = new EnrouteCatalogStore();
  const enrouteDownloads = new EnrouteDownloadsStore();
  const waypoints = new WaypointsStore();
  const mapState = new MapState();
  const settings = new SettingsStore();
  const aircraft = new AircraftStore();
  const pilots = new PilotsStore();
  const glidePerformance = new GlidePerformanceStore();
  const load = new LoadStore();
  const qnh = new QnhStore();
  const traffic = new TrafficStore();
  const navigation = new NavigationStore();
  const flightBoundaryQuestion = new FlightBoundaryQuestionStore();
  const testMode = new URLSearchParams(window.location.search).get('testMode') === '1';
  const inTauri = '__TAURI_INTERNALS__' in window;
  const client = inTauri ? new TauriClient() : new FakeClient();
  const trail = new TrailStore(client);
  const replay = new ReplayStore(client);
  const dataActivation = new DataActivation(client, airspace, waypoints, basemaps, terrain);
  let debugRecording = $state.raw<DebugRecordingStatus>({ activeFile: null, lastError: null });

  onMount(() => {
    let subscription = client.subscribeDebugRecordingStatus(
      (status) => (debugRecording = status),
      (error) => console.warn('Could not subscribe to the debug recording status', error),
    );
    return () => {
      void subscription.close().catch((error: unknown) => {
        console.warn('Could not close the debug recording status subscription', error);
      });
    };
  });

  const appContext = {
    get debugRecording() {
      return debugRecording;
    },
    navigation,
    client,
    dataActivation,
    airspace,
    basemaps,
    terrain,
    enrouteCatalog,
    enrouteDownloads,
    waypoints,
    externalDevices,
    instruments,
    mapState,
    settings,
    aircraft,
    pilots,
    glidePerformance,
    load,
    qnh,
    replay,
    traffic,
    trail,
  } satisfies AppContext;

  setAppContext(appContext);
  setReplayContext(replay);

  beforeNavigate(closeTopmostLayer);

  onMount(() => enrouteCatalog.watchUpdates(client, basemaps, terrain));

  const controlSheet = $derived(page.route.id?.startsWith('/(control-sheet)/'));
  /** The map inspector, the control sheets, and the weather view show above the map. */
  const mapOverlay = $derived(
    controlSheet || page.route.id === '/weather' || page.route.id?.startsWith('/(map-inspector)/'),
  );

  // The map inspector suspends follow mode until the user returns to the map or opens a control sheet.
  $effect(() => {
    if (page.url.pathname === '/' || controlSheet) untrack(() => mapState.resumeFollow());
  });

  // Only test mode exposes application state and the fake client to browser automation.
  if (testMode) {
    let testWindow = window as TestWindow;
    testWindow.__updraftApp = appContext;
    if (client instanceof FakeClient) testWindow.__updraftFake = client;
  }

  onMount(() => {
    return client.subscribe((topics, update) => {
      let newMode = update === 'mode';
      if (update !== 'topic') clearTrails();
      if (newMode) leaveMode();
      topics.forEach(applyTopic);
      if (newMode) void replay.loadProfile();
      // The first mode of a page can be a replay that was open before. The page then stays.
      if (newMode && modeNumber > 1 && replay.current) void goto(resolve('/'));
    });
  });

  /** Counts the modes that this page has shown, from 0 before the first topics. */
  let modeNumber = $state(0);

  function clearTrails() {
    trail.clear();
    traffic.clearTrails();
  }

  function leaveMode() {
    if (modeNumber > 0) mapState.startFollow();
    modeNumber++;
  }

  function applyTopic(topic: Topic) {
    externalDevices.apply(topic);
    instruments.apply(topic);
    airspace.apply(topic);
    waypoints.apply(topic);
    dataActivation.apply(topic);
    settings.apply(topic);
    aircraft.apply(topic);
    pilots.apply(topic);
    glidePerformance.apply(topic);
    load.apply(topic);
    qnh.apply(topic);
    replay.apply(topic);
    traffic.apply(topic);
    trail.apply(topic);
    navigation.apply(topic);
    flightBoundaryQuestion.apply(topic);
    if (topic.topic === 'settings') {
      applyLocaleSetting(topic.value.locale);
    }
  }

  onMount(() => {
    let subscription = client.subscribeBasemaps(
      (status) => {
        basemaps.current = status;
        dataActivation.apply({ topic: 'basemap', value: status });
      },
      () => {
        basemaps.error = true;
      },
    );
    return () => {
      void subscription.close().catch((error: unknown) => {
        console.warn('Could not close basemap subscription', error);
      });
    };
  });

  onMount(() => {
    let subscription = client.subscribeTerrain(
      (status) => {
        terrain.current = status;
        dataActivation.apply({ topic: 'terrain', value: status });
      },
      () => {
        terrain.error = true;
      },
    );
    return () => {
      void subscription.close().catch((error: unknown) => {
        console.warn('Could not close terrain subscription', error);
      });
    };
  });

  onMount(() => {
    let subscription = client.subscribeEnrouteCatalog(
      (status) => {
        enrouteCatalog.current = status;
      },
      () => {
        enrouteCatalog.error = true;
      },
    );
    return () => {
      void subscription.close().catch((error: unknown) => {
        console.warn('Could not close Enroute catalog subscription', error);
      });
    };
  });

  onMount(() => {
    let subscription = client.subscribeEnrouteDownloads(
      (status) => {
        enrouteDownloads.current = status;
      },
      () => {
        enrouteDownloads.error = true;
      },
    );
    return () => {
      void subscription.close().catch((error: unknown) => {
        console.warn('Could not close Enroute download subscription', error);
      });
    };
  });

  $effect(() => {
    document.documentElement.lang = getLocale();
  });
</script>

<svelte:head>
  <link rel="icon" href={favicon} />
</svelte:head>

<div class="app">
  <FlightView
    taskSaveFailed={navigation.taskSaveFailed}
    task={navigation.task}
    navigation={navigation.current}
    pins={navigation.pins}
    {client}
    glidePerformance={glidePerformance.current}
    sheetOpen={mapOverlay}
    audio={page.route.id === '/' ? debugRecording.audio : undefined}
    airspace={airspace.current}
    basemapGeneration={basemaps.current?.generation ?? 0}
    terrainGeneration={terrain.current?.generation ?? 0}
    waypoints={waypoints.current}
    instruments={instruments.current}
    hillshadeDirection={settings.current.hillshadeDirection}
    {mapState}
    {modeNumber}
    replay={replay.current}
    replayProfile={replay.profile}
    hasEngine={aircraft.hasEngine}
    {traffic}
    relativeAltitudeDistance={settings.current.relativeAltitudeDistance}
    trafficTrailMode={settings.current.trafficTrailMode}
    {trail}
    trailColorMode={settings.current.trailColorMode}
    ownshipDeadReckoning={settings.current.ownshipDeadReckoning}
    units={settings.current.units}
    climbAverageMethod={settings.current.climbAverageMethod}
    {testMode}
  />
  <FlightBoundaryDialog
    question={flightBoundaryQuestion.current}
    distanceUnit={settings.current.units.distance}
    {client}
  />
  <ReplayOpeningDialog
    opening={replay.opening}
    onCancel={() => void replay.cancelOpening()}
    onChooseAnother={() => void replay.open()}
  />
  {#if mapOverlay}
    <div class="map-overlay">
      {@render children()}
    </div>
  {:else if page.url.pathname !== '/'}
    <div class="route-content">
      {@render children()}
    </div>
  {/if}
</div>

<style>
  .app,
  .route-content,
  .map-overlay {
    position: absolute;
    inset: 0;
  }

  .map-overlay {
    pointer-events: none;
  }
</style>
