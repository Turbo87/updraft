<script lang="ts">
  import '../app.css';
  import 'virtual:uno.css';

  import type { Snippet } from 'svelte';

  import { onMount, untrack } from 'svelte';
  import { beforeNavigate, goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { setAppContext } from '#lib/app-context.js';
  import { AppState } from '#lib/app-state.svelte.js';
  import favicon from '#lib/assets/favicon.svg';
  import { FakeClient } from '#lib/client/fake.js';
  import { TauriClient } from '#lib/client/tauri.js';
  import { closeTopmostLayer } from '#lib/close-on-back.svelte.js';
  import FlightBoundaryDialog from '#lib/flight-view/FlightBoundaryDialog.svelte';
  import FlightView from '#lib/flight-view/FlightView.svelte';
  import { routeInFlight } from '#lib/map/route-in-flight.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { setReplayContext } from '#lib/replay/replay-context.js';
  import ReplayOpeningDialog from '#lib/replay/ReplayOpeningDialog.svelte';

  type TestWindow = Window & {
    __updraftApp?: AppState;
    __updraftFake?: FakeClient;
  };

  type Props = {
    children: Snippet;
  };

  let { children }: Props = $props();

  const testMode = new URLSearchParams(window.location.search).get('testMode') === '1';
  const inTauri = '__TAURI_INTERNALS__' in window;
  const client = inTauri
    ? new TauriClient()
    : new FakeClient({ developerModeAlwaysOn: import.meta.env.DEV });
  const app = new AppState(client);
  const {
    aircraft,
    airspace,
    basemaps,
    engineRunPrompt,
    flightBoundaryQuestion,
    glidePerformance,
    instruments,
    mapState,
    navigation,
    reachedPoint,
    replay,
    settings,
    taskEditor,
    terrain,
    traffic,
    trafficRecords,
    trail,
    waypoints,
  } = app;

  setAppContext(app);
  setReplayContext(replay);

  beforeNavigate(closeTopmostLayer);

  onMount(() => app.connect(() => void goto(resolve('/'))));

  const controlSheet = $derived(page.route.id?.startsWith('/(control-sheet)/'));
  const taskEditorOpen = $derived(page.route.id === '/task');
  /** The map inspector, the control sheets, the task editor, and the weather view show above the map. */
  const mapOverlay = $derived(
    controlSheet ||
      taskEditorOpen ||
      page.route.id === '/weather' ||
      page.route.id?.startsWith('/(map-inspector)/'),
  );

  const flightViewUncovered = $derived(page.route.id === '/');

  // The map inspector and the task editor suspend follow mode until the user returns to the map or
  // opens a control sheet.
  $effect(() => {
    if (page.url.pathname === '/' || controlSheet) untrack(() => mapState.resumeFollow());
  });

  // Only test mode exposes application state and the fake client to browser automation.
  if (testMode) {
    let testWindow = window as TestWindow;
    testWindow.__updraftApp = app;
    if (client instanceof FakeClient) testWindow.__updraftFake = client;
  }

  $effect(() => {
    document.documentElement.lang = getLocale();
  });
</script>

<svelte:head>
  <link rel="icon" href={favicon} />
</svelte:head>

<div class="app">
  <FlightView
    taskId={navigation.task.id}
    taskSaveFailed={navigation.taskSaveFailed}
    detectedStart={navigation.detectedStart}
    startProblems={navigation.taskValues}
    reachedPoint={reachedPoint.current}
    {engineRunPrompt}
    taskPoints={taskEditor.points}
    taskZones={navigation.task.zones}
    nextTaskPointId={navigation.task.target}
    routeInFlight={routeInFlight(navigation.task, navigation.taskValues)}
    navigation={navigation.current}
    pins={navigation.pins}
    {client}
    glidePerformance={glidePerformance.current}
    sheetOpen={mapOverlay}
    {taskEditorOpen}
    uncovered={flightViewUncovered}
    audio={flightViewUncovered ? app.debugRecording.audio : undefined}
    airspace={airspace.current}
    basemapGeneration={basemaps.current?.generation ?? 0}
    terrainGeneration={terrain.current?.generation ?? 0}
    waypoints={waypoints.current}
    instruments={instruments.current}
    {mapState}
    modeNumber={app.modeNumber}
    replay={replay.current}
    replayProfile={replay.profile}
    hasEngine={aircraft.hasEngine}
    {traffic}
    trafficRecords={trafficRecords.current}
    {trail}
    settings={settings.current}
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
