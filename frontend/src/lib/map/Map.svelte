<script lang="ts">
  import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
  import type { Navigation as NavigationState } from '#lib/protocol/generated/Navigation.js';
  import type { Task } from '#lib/protocol/generated/Task.js';

  import 'maplibre-gl/dist/maplibre-gl.css';
  import 'svelte-maplibre-gl/vite';

  import type { GeoJSONSourceSpecification, MapEventType, MapMouseEvent } from 'maplibre-gl';
  import type { UpdraftClient } from '#lib/client/index.js';
  import type { MapState } from '#lib/map-state.svelte.js';
  import type { AirspaceStatus } from '#lib/protocol/generated/AirspaceStatus.js';
  import type { HillshadeDirection } from '#lib/protocol/generated/HillshadeDirection.js';
  import type { Instruments } from '#lib/protocol/generated/Instruments.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';
  import type { RelativeAltitudeDistance } from '#lib/protocol/generated/RelativeAltitudeDistance.js';
  import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';
  import type { TrafficTrailMode } from '#lib/protocol/generated/TrafficTrailMode.js';
  import type { TrailColorMode } from '#lib/protocol/generated/TrailColorMode.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { WaypointStatus } from '#lib/protocol/generated/WaypointStatus.js';
  import type { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import type { TrailStore } from '#lib/stores/trail.svelte.js';
  import type { GroundMotion } from './dead-reckoning';
  import type { TrafficLabelOptions } from './traffic';

  import { untrack } from 'svelte';
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { BackgroundLayer, GeoJSONSource, MapLibre } from 'svelte-maplibre-gl';

  import Airspace from './Airspace.svelte';
  import Arrivals from './Arrivals.svelte';
  import { BASEMAP_MIN_ZOOM, getBasemapStyle } from './basemap-style';
  import { DEAD_RECKONING_LIMIT_SECONDS, deadReckon, groundMotion } from './dead-reckoning';
  import MapDebugOverlay from './MapDebugOverlay.svelte';
  import Navigation from './Navigation.svelte';
  import { positionCoordinates } from './ownship';
  import Ownship from './Ownship.svelte';
  import ReturnToPositionButton from './ReturnToPositionButton.svelte';
  import SelectedAirspace from './SelectedAirspace.svelte';
  import TaskRoute from './TaskRoute.svelte';
  import Terrain from './Terrain.svelte';
  import Traffic from './Traffic.svelte';
  import TrafficTrail from './TrafficTrail.svelte';
  import TrafficViewport from './TrafficViewport.svelte';
  import Trail from './Trail.svelte';
  import Waypoints from './Waypoints.svelte';
  import WeatherImage from './WeatherImage.svelte';

  type TestWindow = Window & {
    __updraftTestWaypointData?: GeoJSONSourceSpecification['data'];
    __updraftTestAirspaceData?: GeoJSONSourceSpecification['data'];
  };

  const RETURN_DURATION_MS = 300;
  /** The credits stay on the map, because the About page reads them without the weather view. */
  const SATELLITE_ATTRIBUTION =
    'Satellite images contain <a href="https://view.eumetsat.int/">EUMETSAT</a> Meteosat data';
  const RAIN_ATTRIBUTION =
    'Rain radar from <a href="https://www.eumetnet.eu/">EUMETNET</a> OPERA (<a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>, modified)';
  /** The satellite image stays below this empty layer, and the rain stays above it. */
  const RAIN_ANCHOR = 'rain-anchor';
  /** The airspaces stay below this empty layer, and the task stays above it. */
  const TASK_ANCHOR = 'task-anchor';
  /** The task stays below this empty layer, and the navigation target stays above it. */
  const NAVIGATION_ANCHOR = 'navigation-anchor';
  type Props = {
    task?: Task;
    navigation?: NavigationState | null;
    climbAverageMethod?: ClimbAverageMethod;
    client?: UpdraftClient;
    airspace: AirspaceStatus;
    basemapGeneration?: number;
    terrainGeneration?: number;
    waypoints?: WaypointStatus;
    testWaypointData?: GeoJSONSourceSpecification['data'];
    instruments: Instruments;
    hillshadeDirection: HillshadeDirection;
    mapState: MapState;
    /**
     * The number of the shown mode, or 0 before the first topics. Each mode has its own map layers,
     * so that no update for the previous mode can still arrive.
     */
    modeNumber?: number;
    /** The shown replay, or `null` in normal mode. */
    replay?: ReplayStatus | null;
    traffic: TrafficStore;
    relativeAltitudeDistance: RelativeAltitudeDistance;
    trafficTrailMode: TrafficTrailMode;
    trail: TrailStore;
    trailColorMode: TrailColorMode;
    /** Whether the ownship symbol moves between GPS fixes. */
    ownshipDeadReckoning?: boolean;
    units: UnitSettings;
    testMode?: boolean;
    testAirspaceData?: GeoJSONSourceSpecification['data'];
    onInspect?: (position: LatLon) => void;
  };

  let {
    task,
    navigation = null,
    climbAverageMethod = 'smoothed20s',
    client,
    airspace,
    basemapGeneration = 0,
    terrainGeneration = 0,
    instruments,
    hillshadeDirection,
    mapState,
    modeNumber = 1,
    replay = null,
    traffic,
    relativeAltitudeDistance,
    trafficTrailMode,
    trail,
    trailColorMode,
    ownshipDeadReckoning = true,
    units,
    testMode = false,
    testAirspaceData,
    testWaypointData,
    waypoints = { generation: 0, sources: [] },
    onInspect,
  }: Props = $props();

  let spritesLoaded = $state(false);
  let showHitAreas = $state(false);
  let arrivalsReady = $state(false);
  const map = $derived(mapState.map);
  /** The weather view hides the flight data. Only the ownship stays. */
  const weatherOpen = $derived(mapState.weatherImages !== undefined);
  /** Borders and place names stay above the weather. The blank test style has no such layers. */
  const weatherBeforeId = $derived(testMode ? undefined : 'boundary_3');
  const gps = $derived(instruments.gps);
  const latitudeDegrees = $derived(gps?.position.latitudeDegrees);
  const longitudeDegrees = $derived(gps?.position.longitudeDegrees);
  const position = $derived(
    latitudeDegrees === undefined || longitudeDegrees === undefined
      ? null
      : { latitudeDegrees, longitudeDegrees },
  );
  const altitudeMeters = $derived(gps?.altitudeMeters ?? null);
  const trafficLabelOptions = $derived<TrafficLabelOptions>({
    altitudeUnit: units.altitude,
    verticalSpeedUnit: units.verticalSpeed,
    climbAverageMethod,
    ownship: position && altitudeMeters !== null ? { position, altitudeMeters } : null,
    relativeAltitudeDistance,
  });
  const trackDegrees = $derived(gps?.trackDegrees ?? null);
  const groundSpeedMetersPerSecond = $derived(gps?.groundSpeedMetersPerSecond ?? null);
  const turnRateDegreesPerSecond = $derived(gps?.turnRateDegreesPerSecond ?? null);
  const stale = $derived(gps?.stale ?? true);
  const motion = $derived(
    ownshipDeadReckoning
      ? groundMotion({ groundSpeedMetersPerSecond, trackDegrees, turnRateDegreesPerSecond, stale })
      : null,
  );

  const replaying = $derived(replay !== null);
  /** The symbol stays at the received position, because the replay is paused, seeks, or is too fast. */
  const held = $derived(
    replay !== null && (replay.playback !== 'playing' || replay.speed > 1 || replay.seek !== null),
  );

  /** The first and the last zoom of an animation. */
  type ZoomChange = { from: number; to: number };
  type OwnshipSymbol = { position: LatLon; trackDegrees: number | null };
  type ReceivedOwnship = OwnshipSymbol & { motion: GroundMotion | null; receivedAt: number };
  /** The latest received ownship position and its frontend receive time. */
  let received: ReceivedOwnship | null = null;
  /** The time from which the symbol stays at received positions, or `null` with dead reckoning. */
  let heldAt: number | null = null;
  /** The dead-reckoned ownship that the map shows. */
  let displayed = $state.raw<OwnshipSymbol | null>(null);
  /** The start of the Return to position ease. */
  let returning: { center: LatLon; zoom: ZoomChange | null; startedAt: number } | null = null;
  let frame: number | undefined;
  const mapStyle = $derived(getBasemapStyle(testMode, window.location.origin, basemapGeneration));
  const inlineAirspaceData = $derived(
    testMode ? (testAirspaceData ?? (window as TestWindow).__updraftTestAirspaceData) : undefined,
  );
  const airspaceData = $derived(
    airspace.sources.some((source) => source.type === 'active')
      ? (inlineAirspaceData ??
          (testMode
            ? null
            : `${convertFileSrc('airspace.geojson', 'updraft')}?v=${airspace.generation}`))
      : null,
  );

  const waypointData = $derived(
    waypoints.sources.some((source) => source.type === 'active')
      ? testMode
        ? (testWaypointData ?? (window as TestWindow).__updraftTestWaypointData ?? null)
        : `${convertFileSrc('waypoints.geojson', 'updraft')}?v=${waypoints.generation}`
      : null,
  );

  $effect(() => {
    void waypointData;
    mapState.waypointSourceStatus = 'loading';
  });

  function handleSourceData(event: MapEventType['sourcedata']) {
    if (event.sourceId === 'waypoints' && event.sourceDataType === 'content') {
      mapState.waypointSourceStatus = 'ready';
    }
  }

  function setArrivalsReady(ready: boolean) {
    arrivalsReady = ready;
  }

  function handleSourceError(event: MapEventType['error']) {
    if ('sourceId' in event && event.sourceId === 'waypoints') {
      mapState.waypointSourceStatus = 'failed';
    }
    if ('sourceId' in event && event.sourceId === 'arrivals') {
      console.error('Failed to load arrival resource', event.error);
    }
  }

  // Dead reckoning uses the mode clock, so the time without it does not count.
  // This runs before `receive()`, so it never moves the receive time of a newer position.
  $effect(() => {
    let now = performance.now();
    if (held) heldAt = now;
    else if (heldAt !== null) {
      if (received) received.receivedAt += now - Math.max(heldAt, received.receivedAt);
      heldAt = null;
    }
    untrack(requestFrame);
  });

  // Dead reckoning starts at the receive time, because the frontend clock
  // and the GPS clock are not synchronized.
  $effect(() => {
    let update = position && { position, trackDegrees, motion };
    untrack(() => receive(update));
  });

  $effect(() => {
    if (!map) return;
    // Zoom keeps the ownship at the center while the map follows it.
    let options = mapState.followMode ? { around: 'center' as const } : undefined;
    // `enable()` keeps the options of an enabled scroll zoom.
    map.scrollZoom.disable();
    map.scrollZoom.enable(options);
    map.touchZoomRotate.enable(options);
    untrack(requestFrame);
  });

  // Each change to follow mode eases back to the ownship.
  let following = untrack(() => mapState.followMode);
  $effect(() => {
    let followMode = mapState.followMode;
    untrack(() => {
      if (followMode && !following) startReturn();
      following = followMode;
    });
  });

  $effect(() => () => {
    if (frame !== undefined) cancelAnimationFrame(frame);
  });

  /**
   * Starts dead reckoning from a new position.
   *
   * Other changes only update a symbol that does not move, so that the
   * symbol keeps its dead-reckoned position until the next position.
   *
   * The next animation frame moves the symbol, together with the camera.
   */
  function receive(update: Omit<ReceivedOwnship, 'receivedAt'> | null) {
    if (!update) {
      received = displayed = null;
      return;
    }
    let { latitudeDegrees, longitudeDegrees } = update.position;
    let moved =
      received?.position.latitudeDegrees !== latitudeDegrees ||
      received.position.longitudeDegrees !== longitudeDegrees;
    if (!moved && received?.motion) return;

    received = { ...update, receivedAt: performance.now() };
    requestFrame();
  }

  function requestFrame() {
    frame ??= requestAnimationFrame(renderFrame);
  }

  /** Advances the ownship and the following camera, and requests the next frame while either moves. */
  function renderFrame() {
    frame = undefined;
    if (!received) return;

    let now = performance.now();
    let elapsedSeconds = (now - received.receivedAt) / 1000;
    let motion = heldAt === null ? received.motion : null;
    let next = motion
      ? deadReckon(received.position, motion, elapsedSeconds)
      : { position: received.position, trackDegrees: received.trackDegrees };
    if (
      next.position.latitudeDegrees !== displayed?.position.latitudeDegrees ||
      next.position.longitudeDegrees !== displayed.position.longitudeDegrees ||
      next.trackDegrees !== displayed.trackDegrees
    ) {
      displayed = { position: next.position, trackDegrees: next.trackDegrees };
    }

    let reckoning = motion !== null && elapsedSeconds < DEAD_RECKONING_LIMIT_SECONDS;
    if (follow(next.position, now) || reckoning) requestFrame();
  }

  /**
   * Centers the map on the ownship and returns whether the camera needs more frames.
   *
   * `jumpTo()` stops inertia and other animations, so the camera waits for their
   * end. It also waits during a drag, because a drag turns follow mode off.
   */
  function follow(ownship: LatLon, now: number): boolean {
    if (!map || !mapState.followMode) return false;
    if (map.isMoving()) {
      // A zoom by the user replaces the zoom of the return.
      if (returning) returning.zoom = null;
      let gestures = [map.scrollZoom, map.touchZoomRotate, map.dragRotate, map.touchPitch];
      if (!gestures.some((gesture) => gesture.isActive())) return true;
    }

    let center = ownship;
    let zoom = returning?.zoom?.to;
    let progress = returning ? (now - returning.startedAt) / RETURN_DURATION_MS : 1;
    if (returning && progress < 1) {
      let eased = 1 - (1 - progress) ** 3;
      let { latitudeDegrees, longitudeDegrees } = returning.center;
      if (returning.zoom) {
        zoom = returning.zoom.from + (returning.zoom.to - returning.zoom.from) * eased;
      }
      center = {
        latitudeDegrees: latitudeDegrees + (ownship.latitudeDegrees - latitudeDegrees) * eased,
        longitudeDegrees: longitudeDegrees + (ownship.longitudeDegrees - longitudeDegrees) * eased,
      };
    } else {
      returning = null;
    }

    let current = map.getCenter();
    if (
      current.lat !== center.latitudeDegrees ||
      current.lng !== center.longitudeDegrees ||
      (zoom !== undefined && map.getZoom() !== zoom)
    ) {
      map.jumpTo({ center: positionCoordinates(center), zoom });
    }
    return returning !== null;
  }

  function enterManualMode() {
    mapState.followMode = false;
    if (mapState.followSuspension) mapState.followSuspension.resume = false;
  }

  function handleDragStart(event: MapEventType['dragstart']) {
    let { originalEvent } = event;
    if (!originalEvent) return;
    // A pinch zoom also pans with the center of its two touches. Desktop
    // WebKit and Firefox have no `TouchEvent` global to check for it.
    let pinch = 'touches' in originalEvent && originalEvent.touches.length > 1;
    if (!pinch) enterManualMode();
  }

  /** Starts the Return to position ease from the current camera center. */
  function startReturn() {
    let zoom = mapState.returnZoom;
    mapState.returnZoom = null;
    // Without a position, the animation of a closing map inspector restores the zoom.
    if (received || zoom === null) map?.stop();
    returning =
      map && received
        ? {
            center: {
              latitudeDegrees: map.getCenter().lat,
              longitudeDegrees: map.getCenter().lng,
            },
            zoom: zoom === null ? null : { from: map.getZoom(), to: zoom },
            startedAt: performance.now(),
          }
        : null;
    requestFrame();
  }

  function resumeFollowing() {
    mapState.followMode = true;
  }

  function inspectMapPosition(event: MapMouseEvent) {
    if (weatherOpen) return;
    onInspect?.({
      latitudeDegrees: event.lngLat.lat,
      longitudeDegrees: event.lngLat.lng,
    });
  }
</script>

<div class="map-container">
  <MapLibre
    inlineStyle="height: 100%; width: 100%"
    style={mapStyle}
    minZoom={BASEMAP_MIN_ZOOM}
    {...testMode ? { fadeDuration: 0 } : {}}
    attributionControl={false}
    autoloadGlobalCss={false}
    bind:map={mapState.map}
    bind:bearing={mapState.bearing}
    bind:center={mapState.center}
    bind:pitch={mapState.pitch}
    bind:zoom={mapState.zoom}
    onsourcedata={handleSourceData}
    onerror={handleSourceError}
    onclick={inspectMapPosition}
    ondragstart={handleDragStart}
    onmoveend={requestFrame}
    onload={() => {
      spritesLoaded = true;
    }}
  >
    <GeoJSONSource
      id="satellite-attribution"
      data={{ type: 'FeatureCollection', features: [] }}
      attribution={SATELLITE_ATTRIBUTION}
    />
    <GeoJSONSource
      id="rain-attribution"
      data={{ type: 'FeatureCollection', features: [] }}
      attribution={RAIN_ATTRIBUTION}
    />
    {#if !testMode}
      <!-- A URL change does not cancel pending DEM tile requests. -->
      {#key terrainGeneration}
        <Terrain
          generation={terrainGeneration}
          {hillshadeDirection}
          wind={instruments.derived?.wind ?? null}
          solarPosition={instruments.solarPosition}
        />
      {/key}
    {/if}
    {#key modeNumber}
      {#if weatherOpen}
        {#if spritesLoaded}
          {@const { satellite, rain } = mapState.weatherImages!}
          <BackgroundLayer
            id={RAIN_ANCHOR}
            beforeId={weatherBeforeId}
            layout={{ visibility: 'none' }}
          />
          {#if satellite}
            <WeatherImage layer="satellite" image={satellite} beforeId={RAIN_ANCHOR} {testMode} />
          {/if}
          {#if rain}
            <WeatherImage layer="rain" image={rain} beforeId={weatherBeforeId} {testMode} />
          {/if}
          {#if displayed}
            <Ownship position={displayed.position} trackDegrees={displayed.trackDegrees} />
          {/if}
        {/if}
      {:else}
        {#if spritesLoaded}
          <Trail {trail} colorMode={trailColorMode} />
          <TrafficTrail
            {traffic}
            mode={trafficTrailMode}
            ownship={position}
            {climbAverageMethod}
            replaySpeed={replay?.speed}
          />
          <BackgroundLayer
            id={TASK_ANCHOR}
            beforeId="traffic-trail"
            layout={{ visibility: 'none' }}
          />
          <BackgroundLayer
            id={NAVIGATION_ANCHOR}
            beforeId="traffic-trail"
            layout={{ visibility: 'none' }}
          />
          {#if task}<TaskRoute {task} beforeId={NAVIGATION_ANCHOR} />{/if}
          {#if navigation?.position}
            <Navigation
              position={navigation.position}
              ownship={position}
              beforeId="traffic-trail"
            />
          {/if}
          <Traffic {traffic} labelOptions={trafficLabelOptions} {showHitAreas} />
          {#if displayed}
            <Ownship position={displayed.position} trackDegrees={displayed.trackDegrees} />
          {/if}
          {#if airspaceData}
            <Airspace
              data={airspaceData}
              beforeId={TASK_ANCHOR}
              dimmed={mapState.selectedAirspace !== undefined}
            />
            {#if mapState.selectedAirspace}
              <SelectedAirspace airspace={mapState.selectedAirspace} beforeId={TASK_ANCHOR} />
            {/if}
          {/if}
          {#if waypointData}
            <Waypoints data={waypointData} {showHitAreas} showLandables={!arrivalsReady} />
            {#if client && map}
              <Arrivals
                {client}
                {map}
                generation={waypoints.generation}
                altitudeUnit={units.altitude}
                onReady={setArrivalsReady}
              />
            {/if}
          {/if}
        {/if}
        {#if client && map && modeNumber > 0 && !replaying}<TrafficViewport {client} {map} />{/if}
      {/if}
    {/key}
  </MapLibre>
  {#if !mapState.followMode && !mapState.followSuspension}
    <ReturnToPositionButton onClick={resumeFollowing} />
  {/if}
  <MapDebugOverlay {map} {instruments} {units} bind:showHitAreas />
</div>

<style>
  .map-container {
    position: relative;
    width: 100%;
    height: 100%;
  }
</style>
