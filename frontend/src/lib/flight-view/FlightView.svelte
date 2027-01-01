<script lang="ts">
  import type { AudioStatus, ReplayProfile, UpdraftClient } from '#lib/client/index.js';
  import type { MapState } from '#lib/map-state.svelte.js';
  import type { RouteInFlight } from '#lib/map/route-in-flight.js';
  import type { AirspaceStatus } from '#lib/protocol/generated/AirspaceStatus.js';
  import type { Instruments } from '#lib/protocol/generated/Instruments.js';
  import type { Navigation as NavigationState } from '#lib/protocol/generated/Navigation.js';
  import type { PinnedTarget } from '#lib/protocol/generated/PinnedTarget.js';
  import type { PublishedGlidePerformance } from '#lib/protocol/generated/PublishedGlidePerformance.js';
  import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';
  import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
  import type { Settings } from '#lib/protocol/generated/Settings.js';
  import type { TaskId } from '#lib/protocol/generated/TaskId.js';
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
  import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';
  import type { TrafficRecords } from '#lib/protocol/generated/TrafficRecords.js';
  import type { WaypointStatus } from '#lib/protocol/generated/WaypointStatus.js';
  import type { EngineRunPromptStore } from '#lib/stores/engine-run-prompt.svelte.js';
  import type { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import type { TrailStore } from '#lib/stores/trail.svelte.js';
  import type { ReachedPoint, StartProblems } from '#lib/task/progress.js';

  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { openPerformanceFromMap, taskRoute } from '#lib/control-sheet-history.js';
  import { openNearby } from '#lib/map-inspector-history.js';
  import Map from '#lib/map/Map.svelte';
  import MapOverlayControl from '#lib/MapOverlayControl.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ReplayBar from '#lib/replay/ReplayBar.svelte';
  import { startProblemTexts } from '#lib/task/progress.js';
  import AudioControl from './AudioControl.svelte';
  import DebugPanel from './DebugPanel.svelte';
  import DetectedStartBar from './DetectedStartBar.svelte';
  import EngineRunBar from './EngineRunBar.svelte';
  import { flightInfoboxes } from './infobox/fields';
  import InfoboxDock from './infobox/InfoboxDock.svelte';
  import PinnedTargets from './PinnedTargets.svelte';
  import ReachedPointMessage from './ReachedPointMessage.svelte';
  import TargetBar from './TargetBar.svelte';
  import WaterDumpControl from './WaterDumpControl.svelte';

  type Props = {
    pins?: PinnedTarget[];
    /** The points of the task with the changes that the core has not published yet. */
    taskPoints?: TaskPoint[];
    /** The zones of the rule set by the role of a point. */
    taskZones?: RuleSetZones;
    /** The ID of the next point of the task, or `null` without one. */
    nextTaskPointId?: number | null;
    /** The route in flight of an AAT. */
    routeInFlight?: RouteInFlight | null;
    taskId: TaskId;
    taskSaveFailed?: boolean;
    /** The start that the pilot can accept or ignore. */
    detectedStart?: TaskTime | null;
    /** By how much the last start was above the limits of the task. */
    startProblems?: StartProblems;
    /** The point of the task that the map shows as reached. */
    reachedPoint?: ReachedPoint | null;
    /** The question to the pilot about a detected engine run. */
    engineRunPrompt: EngineRunPromptStore;
    navigation?: NavigationState | null;
    client: UpdraftClient;
    audio?: AudioStatus;
    glidePerformance: PublishedGlidePerformance;
    /** A sheet covers a part of the map, so the map has no space for the controls at its bottom. */
    sheetOpen?: boolean;
    /**
     * The task editor is the open sheet. The map then has the labels of the task and no distance circles,
     * and a tap on it must not open the map inspector.
     */
    taskEditorOpen?: boolean;
    /** Whether no page, no sheet, and no weather view covers the Flight View. */
    uncovered?: boolean;
    airspace: AirspaceStatus;
    basemapGeneration?: number;
    terrainGeneration?: number;
    waypoints?: WaypointStatus;
    instruments: Instruments;
    mapState: MapState;
    modeNumber?: number;
    replay?: ReplayStatus | null;
    /** `null` until the page has loaded the profile of `replay`. */
    replayProfile?: ReplayProfile | null;
    /** Whether the active aircraft can have an engine. */
    hasEngine?: boolean;
    traffic: TrafficStore;
    trafficRecords?: TrafficRecords;
    trail: TrailStore;
    settings: Settings;
    testMode?: boolean;
  };

  let {
    taskPoints,
    taskZones,
    nextTaskPointId,
    routeInFlight,
    taskId,
    taskSaveFailed = false,
    detectedStart = null,
    startProblems,
    reachedPoint = null,
    engineRunPrompt,
    navigation = null,
    pins = [],
    client,
    audio,
    glidePerformance,
    sheetOpen = false,
    taskEditorOpen = false,
    uncovered = false,
    airspace,
    basemapGeneration,
    terrainGeneration,
    waypoints,
    instruments,
    mapState,
    modeNumber,
    replay = null,
    replayProfile = null,
    hasEngine = true,
    traffic,
    trafficRecords,
    trail,
    settings,
    testMode = false,
  }: Props = $props();

  /** The height at the bottom of the map that the replay bar covers, in CSS pixels. */
  let replayCover = $state(0);

  let audioPanel = $derived(page.state.audioPanel ?? false);

  function setAudioPanel(open: boolean) {
    if (open) {
      void goto(resolve('/'), { shallow: true, state: { audioPanel: true } });
    } else if (audioPanel) {
      // Another status can arrive before Back updates the page state.
      audioPanel = false;
      history.back();
    }
  }

  function warnReplayFailure(error: unknown) {
    console.warn('Could not control the replay', error);
  }

  /** Removes the engine run of the prompt, or brings it back. */
  function setEngineRunRemoved(removed: boolean) {
    let run = engineRunPrompt.current?.run;
    if (!run) return;
    client
      .setEngineRunRemoved(run.start, removed)
      .catch((error) => console.warn('Could not change the engine run', error));
  }

  function toggleDebugPanel(event: KeyboardEvent) {
    if (!uncovered || !settings.developerMode) return;
    if (event.repeat || event.key.toLowerCase() !== 'd') return;
    client
      .changeSetting({ type: 'debugPanel', enabled: !settings.debugPanel })
      .catch((error) => console.warn('Could not change the debug panel', error));
  }

  const units = $derived(settings.units);
  const weatherOpen = $derived(mapState.weatherImages !== undefined);
  /** The weather view and the task editor hide the infoboxes, the targets, and the map controls. */
  const mapOnly = $derived(weatherOpen || taskEditorOpen);
  const hasTarget = $derived(!mapOnly && (navigation !== null || pins.some((pin) => !pin.primary)));
  const hasReturnControl = $derived(!mapState.followMode && !mapState.followSuspension);
  const dumping = $derived(glidePerformance.dump?.running ?? false);
  const hasTaskMessage = $derived(detectedStart !== null || reachedPoint !== null);
  const hasCenterControl = $derived(
    !sheetOpen && (audio !== undefined || dumping || hasTaskMessage),
  );
  /** The page that the target bar and the pin of the task open. */
  const taskHref = $derived(resolve(taskRoute(taskPoints?.length ?? 0)));
  const infoboxes = $derived(flightInfoboxes(instruments, glidePerformance, units));
</script>

<svelte:window onkeydown={toggleDebugPanel} />

<section class="flight-view" aria-label={m.flight_view()}>
  <div class="main">
    {#if taskSaveFailed && !taskEditorOpen}
      <p role="alert"><a href={resolve('/task')}>{m.task_failed()}</a></p>
    {/if}
    {#if !mapOnly}
      {#if navigation}
        <TargetBar
          {navigation}
          {units}
          {...navigation.target.type === 'task' && { href: taskHref }}
        />
      {/if}
      <PinnedTargets {pins} {units} hasPrimary={navigation !== null} {taskHref} />
    {/if}
    <div
      class={['map', { 'has-target': hasTarget, 'full-height': mapOnly }]}
      style:--map-bottom-cover="{replayCover}px"
    >
      <Map
        {taskPoints}
        {taskZones}
        {nextTaskPointId}
        {routeInFlight}
        showTaskLabels={taskEditorOpen}
        {navigation}
        {client}
        {airspace}
        {basemapGeneration}
        {terrainGeneration}
        {waypoints}
        {instruments}
        {mapState}
        {modeNumber}
        {replay}
        {traffic}
        {trafficRecords}
        {trail}
        {settings}
        {testMode}
        onInspect={taskEditorOpen ? undefined : openNearby}
      />
      {#if uncovered && settings.developerMode && settings.debugPanel}
        <DebugPanel {mapState} {instruments} {units} />
      {/if}
      {#if replay && !mapOnly}
        {#key modeNumber}
          <ReplayBar
            status={replay}
            profile={replayProfile}
            onPlayingChange={(playing) => client.setReplayPlaying(playing).catch(warnReplayFailure)}
            onStep={() => client.stepReplay().catch(warnReplayFailure)}
            onSpeedChange={(speed) => client.setReplaySpeed(speed).catch(warnReplayFailure)}
            onSeek={(time) => client.seekReplay(time).catch(warnReplayFailure)}
            altitudeUnit={units.altitude}
            {hasEngine}
            removedEngineRuns={trail.removedEngineRuns}
            onStop={() => client.stopReplay().catch(warnReplayFailure)}
            onCoverChange={(pixels) => (replayCover = pixels)}
            {hasCenterControl}
          />
        {/key}
      {/if}
      {#if !mapOnly}
        <div class="overlay">
          <MapOverlayControl
            href={resolve('/menu')}
            icon="i-mdi-menu"
            label={m.main_menu_heading()}
          />
        </div>
      {/if}
      {#if !sheetOpen}
        <div class={['controls', { 'beside-control': hasReturnControl }]}>
          <ReachedPointMessage
            point={reachedPoint}
            speedUnit={units.speed}
            altitudeUnit={units.altitude}
          />
          {#if engineRunPrompt.current}
            <EngineRunBar
              prompt={engineRunPrompt.current}
              onConfirm={() => engineRunPrompt.close()}
              onRemove={() => setEngineRunRemoved(true)}
              onUndo={() => setEngineRunRemoved(false)}
            />
          {/if}
          {#if detectedStart}
            <DetectedStartBar
              start={detectedStart}
              problems={startProblems &&
                startProblemTexts(startProblems, units.altitude, units.speed)}
              disabled={replay !== null && replay.seek !== null}
              onAccept={() => client.changeTask(taskId, { type: 'acceptStart' })}
              onIgnore={() => client.changeTask(taskId, { type: 'ignoreStart' })}
            />
          {/if}
          {#if audio}
            <AudioControl
              bind:open={() => audioPanel, setAudioPanel}
              status={audio}
              onStop={() => client.setDebugAudio('off')}
            />
          {/if}
          <WaterDumpControl
            performance={glidePerformance}
            unit={units.volume}
            setWaterDump={(running) => client.setWaterDump(running)}
            onOpenPerformance={openPerformanceFromMap}
          />
        </div>
      {/if}
    </div>
  </div>
  {#if !mapOnly}<InfoboxDock {infoboxes} />{/if}
</section>

<style>
  .flight-view {
    position: relative;
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
    /* The infoboxes do not fit above an open on-screen keyboard. They must not show below the page. */
    overflow: hidden;
  }

  .main {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    min-height: 0;
  }
  .map.has-target {
    --safe-area-top: 0px;
  }
  .map {
    --safe-area-bottom: 0px;
    position: relative;
    flex: 1;
    min-width: 0;
    min-height: 0;
  }

  @media (orientation: landscape) {
    .flight-view {
      flex-direction: row;
    }
    .map {
      --safe-area-right: 0px;
      --safe-area-bottom: inherit;
    }
  }

  /* Without the infoboxes, the map touches all edges of the screen. */
  .map.full-height {
    --safe-area-right: inherit;
    --safe-area-bottom: inherit;
  }

  .overlay {
    position: absolute;
    top: calc(1rem + var(--safe-area-top));
    right: calc(1rem + var(--safe-area-right));
  }

  .controls {
    position: absolute;
    right: calc(1rem + var(--safe-area-right));
    bottom: calc(1rem + var(--safe-area-bottom) + var(--map-bottom-cover));
    left: calc(1rem + var(--safe-area-left));
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-2);
    /* A tap beside the control reaches the map. */
    pointer-events: none;
  }

  /* Leaves the space for the Return to position control. */
  .controls.beside-control {
    right: calc(1.5rem + var(--target-flight) + var(--safe-area-right));
  }

  .controls > :global(*) {
    pointer-events: auto;
  }
</style>
