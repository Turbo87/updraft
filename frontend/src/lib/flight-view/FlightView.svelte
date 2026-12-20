<script lang="ts">
  import type { AudioStatus, ReplayProfile, UpdraftClient } from '#lib/client/index.js';
  import type { MapState } from '#lib/map-state.svelte.js';
  import type { AirspaceStatus } from '#lib/protocol/generated/AirspaceStatus.js';
  import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
  import type { HillshadeDirection } from '#lib/protocol/generated/HillshadeDirection.js';
  import type { Instruments } from '#lib/protocol/generated/Instruments.js';
  import type { Navigation as NavigationState } from '#lib/protocol/generated/Navigation.js';
  import type { PinnedTarget } from '#lib/protocol/generated/PinnedTarget.js';
  import type { PublishedGlidePerformance } from '#lib/protocol/generated/PublishedGlidePerformance.js';
  import type { RelativeAltitudeDistance } from '#lib/protocol/generated/RelativeAltitudeDistance.js';
  import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';
  import type { Task } from '#lib/protocol/generated/Task.js';
  import type { TrafficTrailMode } from '#lib/protocol/generated/TrafficTrailMode.js';
  import type { TrailColorMode } from '#lib/protocol/generated/TrailColorMode.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { WaypointStatus } from '#lib/protocol/generated/WaypointStatus.js';
  import type { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import type { TrailStore } from '#lib/stores/trail.svelte.js';

  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { openPerformanceFromMap } from '#lib/control-sheet-history.js';
  import { openNearby } from '#lib/map-inspector-history.svelte.js';
  import Map from '#lib/map/Map.svelte';
  import MapOverlayControl from '#lib/MapOverlayControl.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ReplayBar from '#lib/replay/ReplayBar.svelte';
  import AudioControl from './AudioControl.svelte';
  import { flightInfoboxes } from './infobox/fields';
  import InfoboxDock from './infobox/InfoboxDock.svelte';
  import PinnedTargets from './PinnedTargets.svelte';
  import TargetBar from './TargetBar.svelte';
  import WaterDumpControl from './WaterDumpControl.svelte';

  type Props = {
    pins?: PinnedTarget[];
    task?: Task;
    taskSaveFailed?: boolean;
    navigation?: NavigationState | null;
    climbAverageMethod?: ClimbAverageMethod;
    client: UpdraftClient;
    audio?: AudioStatus;
    glidePerformance: PublishedGlidePerformance;
    /** A sheet covers a part of the map, so the map has no space for the water dump. */
    sheetOpen?: boolean;
    airspace: AirspaceStatus;
    basemapGeneration?: number;
    terrainGeneration?: number;
    waypoints?: WaypointStatus;
    instruments: Instruments;
    hillshadeDirection: HillshadeDirection;
    mapState: MapState;
    modeNumber?: number;
    replay?: ReplayStatus | null;
    /** `null` until the page has loaded the profile of `replay`. */
    replayProfile?: ReplayProfile | null;
    /** Whether the active aircraft can have an engine. */
    hasEngine?: boolean;
    traffic: TrafficStore;
    relativeAltitudeDistance: RelativeAltitudeDistance;
    trafficTrailMode: TrafficTrailMode;
    trail: TrailStore;
    trailColorMode: TrailColorMode;
    ownshipDeadReckoning?: boolean;
    units: UnitSettings;
    testMode?: boolean;
  };

  let {
    task,
    taskSaveFailed = false,
    navigation = null,
    pins = [],
    climbAverageMethod = 'smoothed20s',
    client,
    audio,
    glidePerformance,
    sheetOpen = false,
    airspace,
    basemapGeneration,
    terrainGeneration,
    waypoints,
    instruments,
    hillshadeDirection,
    mapState,
    modeNumber,
    replay = null,
    replayProfile = null,
    hasEngine = true,
    traffic,
    relativeAltitudeDistance,
    trafficTrailMode,
    trail,
    trailColorMode,
    ownshipDeadReckoning,
    units,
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

  const weatherOpen = $derived(mapState.weatherImages !== undefined);
  const dumping = $derived(glidePerformance.dump?.running ?? false);
  const infoboxes = $derived(flightInfoboxes(instruments, units));
</script>

<section class="flight-view" aria-label={m.flight_view()}>
  <div class="main">
    {#if taskSaveFailed}<p role="alert"><a href={resolve('/task')}>{m.task_failed()}</a></p>{/if}
    {#if !weatherOpen}
      {#if navigation}<TargetBar {navigation} {units} />{/if}
      <PinnedTargets {pins} {units} hasPrimary={navigation !== null} />
    {/if}
    <div
      class="map"
      class:has-target={!weatherOpen && (navigation !== null || pins.some((pin) => !pin.primary))}
      class:full-height={weatherOpen}
      style:--map-bottom-cover="{replayCover}px"
    >
      <Map
        {task}
        {navigation}
        {climbAverageMethod}
        {client}
        {airspace}
        {basemapGeneration}
        {terrainGeneration}
        {waypoints}
        {instruments}
        {hillshadeDirection}
        {mapState}
        {modeNumber}
        {replay}
        {traffic}
        {relativeAltitudeDistance}
        {trafficTrailMode}
        {trail}
        {trailColorMode}
        {ownshipDeadReckoning}
        {units}
        {testMode}
        onInspect={openNearby}
      />
      {#if replay}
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
            onStop={() => client.stopReplay().catch(warnReplayFailure)}
            onCoverChange={(pixels) => (replayCover = pixels)}
            hasCenterControl={!sheetOpen && (audio !== undefined || dumping)}
          />
        {/key}
      {/if}
      {#if !weatherOpen}
        <div class="overlay">
          <MapOverlayControl
            href={resolve('/menu')}
            icon="i-mdi-menu"
            label={m.main_menu_heading()}
          />
        </div>
      {/if}
      {#if !sheetOpen}
        <div
          class="controls"
          class:beside-control={!mapState.followMode && !mapState.followSuspension}
        >
          {#if audio}
            <AudioControl
              bind:open={() => audioPanel, setAudioPanel}
              status={audio}
              onStop={() => client.setDebugAudio(false)}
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
  {#if !weatherOpen}<InfoboxDock {infoboxes} />{/if}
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
