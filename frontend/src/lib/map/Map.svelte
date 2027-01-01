<script lang="ts">
  import type { Navigation as NavigationState } from '#lib/protocol/generated/Navigation.js';
  import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
  import type { Settings } from '#lib/protocol/generated/Settings.js';
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

  import 'maplibre-gl/dist/maplibre-gl.css';
  import 'svelte-maplibre-gl/vite';

  import type { GeoJSONSourceSpecification, MapEventType, MapMouseEvent, Tile } from 'maplibre-gl';
  import type { UpdraftClient } from '#lib/client/index.js';
  import type { MapState } from '#lib/map-state.svelte.js';
  import type { AirspaceStatus } from '#lib/protocol/generated/AirspaceStatus.js';
  import type { Instruments } from '#lib/protocol/generated/Instruments.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';
  import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';
  import type { TrafficRecords } from '#lib/protocol/generated/TrafficRecords.js';
  import type { WaypointStatus } from '#lib/protocol/generated/WaypointStatus.js';
  import type { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import type { TrailStore } from '#lib/stores/trail.svelte.js';
  import type { RouteInFlight as RouteInFlightState } from './route-in-flight';
  import type { TrafficLabelOptions } from './traffic';

  import { convertFileSrc } from '@tauri-apps/api/core';
  import { BackgroundLayer, GeoJSONSource, MapLibre } from 'svelte-maplibre-gl';

  import { MIN_WAYPOINT_ZOOM } from '#lib/waypoints.js';
  import Airspace from './Airspace.svelte';
  import Arrivals from './Arrivals.svelte';
  import { getBasemapStyle } from './basemap-style';
  import { groundMotion } from './dead-reckoning';
  import DistanceCircles from './DistanceCircles.svelte';
  import FlightTrack from './FlightTrack.svelte';
  import Navigation from './Navigation.svelte';
  import { createOwnshipFollower } from './ownship-follower.svelte.js';
  import Ownship from './Ownship.svelte';
  import ReturnToPositionButton from './ReturnToPositionButton.svelte';
  import RouteInFlight from './RouteInFlight.svelte';
  import SelectedAirspace from './SelectedAirspace.svelte';
  import SelectedTraffic from './SelectedTraffic.svelte';
  import { routeCoordinates } from './task-route';
  import TaskLabels from './TaskLabels.svelte';
  import TaskRoute from './TaskRoute.svelte';
  import Terrain from './Terrain.svelte';
  import { climbsInThermals, hasImportantWarning } from './traffic';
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

  /**
   * The smallest zoom of the camera. An out-and-return task of 1000 km fits on a phone in portrait.
   */
  const MIN_ZOOM = 4;
  /**
   * The smallest zoom with an arrival subscription. The map shows the arrivals from
   * `MIN_WAYPOINT_ZOOM` on, so the first ones have time to load when the pilot zooms in.
   */
  const MIN_ARRIVAL_ZOOM = MIN_WAYPOINT_ZOOM - 0.5;
  /** The credits stay on the map, because the About page reads them without the weather view. */
  const SATELLITE_ATTRIBUTION =
    'Satellite images contain <a href="https://view.eumetsat.int/">EUMETSAT</a> Meteosat data';
  const RAIN_ATTRIBUTION =
    'Rain radar from <a href="https://www.eumetnet.eu/">EUMETNET</a> OPERA (<a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>, modified)';
  /** The satellite image stays below this empty layer, and the rain stays above it. */
  const RAIN_ANCHOR = 'rain-anchor';
  /** The rain stays below this empty layer, and the distance circles stay above it. */
  const DISTANCE_CIRCLES_ANCHOR = 'distance-circles-anchor';
  /** The airspaces stay below this empty layer, and the task stays above it. */
  const TASK_ANCHOR = 'task-anchor';
  /** The task stays below this empty layer, and the navigation target stays above it. */
  const NAVIGATION_ANCHOR = 'navigation-anchor';
  /** The navigation target stays below this empty layer, and the marks of a flight stay above it. */
  const FLIGHT_MARKS_ANCHOR = 'flight-marks-anchor';
  /** The waypoints stay below this empty layer, and the large marks of the targets stay above it. */
  const WAYPOINT_ANCHOR = 'waypoint-anchor';
  /** All other layers stay below this empty layer, and the labels of the task stay above it. */
  const TASK_LABEL_ANCHOR = 'task-label-anchor';
  type Props = {
    taskPoints?: TaskPoint[];
    /** The zones of the rule set. The map shows no zones and no labels of the task without them. */
    taskZones?: RuleSetZones;
    /** The ID of the next point, or `null` without one. Its zone has a thicker line. */
    nextTaskPointId?: number | null;
    /** Replaces the route through the centers of the task points, except with `showTaskLabels`. */
    routeInFlight?: RouteInFlightState | null;
    /**
     * Shows the roles and the names of the task points, and the lengths of the legs. Hides the distance
     * circles and the mark of the next zone.
     */
    showTaskLabels?: boolean;
    navigation?: NavigationState | null;
    client?: UpdraftClient;
    airspace: AirspaceStatus;
    basemapGeneration?: number;
    terrainGeneration?: number;
    waypoints?: WaypointStatus;
    testWaypointData?: GeoJSONSourceSpecification['data'];
    instruments: Instruments;
    mapState: MapState;
    /**
     * The number of the shown mode, or 0 before the first topics. Each mode has its own map layers,
     * so that no update for the previous mode can still arrive.
     */
    modeNumber?: number;
    /** The shown replay, or `null` in normal mode. */
    replay?: ReplayStatus | null;
    traffic: TrafficStore;
    trafficRecords?: TrafficRecords;
    trail: TrailStore;
    settings: Settings;
    testMode?: boolean;
    testAirspaceData?: GeoJSONSourceSpecification['data'];
    /** Runs for a map tap with its position and the map zoom at the tap. */
    onInspect?: (position: LatLon, zoom: number) => void;
  };

  let {
    taskPoints = [],
    taskZones,
    nextTaskPointId = null,
    routeInFlight = null,
    showTaskLabels = false,
    navigation = null,
    client,
    airspace,
    basemapGeneration = 0,
    terrainGeneration = 0,
    instruments,
    mapState,
    modeNumber = 1,
    replay = null,
    traffic,
    trafficRecords = {},
    trail,
    settings,
    testMode = false,
    testAirspaceData,
    testWaypointData,
    waypoints = { generation: 0, sources: [] },
    onInspect,
  }: Props = $props();

  let spritesLoaded = $state(false);
  let idleReached = $state(false);
  let arrivalsReady = $state(false);
  const map = $derived(mapState.map);
  /** The weather view hides the flight data, except the ownship and the distance circles. */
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
  const units = $derived(settings.units);
  const importantWarning = $derived([...traffic.current.values()].some(hasImportantWarning));
  const showHitAreas = $derived(settings.developerMode && settings.hitAreas);
  /** In the task editor, the distances from the ownship rarely matter, and the task needs the space. */
  const showDistanceCircles = $derived(settings.distanceCircles && !showTaskLabels);
  /** The task editor shows the centers, because these are the places that the pilot edits there. */
  const shownRouteInFlight = $derived(showTaskLabels ? null : routeInFlight);
  const trafficLabelOptions = $derived<TrafficLabelOptions>({
    altitudeUnit: units.altitude,
    verticalSpeedUnit: units.verticalSpeed,
    climbAverageMethod: settings.climbAverageMethod,
    ownship: position && altitudeMeters !== null ? { position, altitudeMeters } : null,
    relativeAltitudeDistance: settings.relativeAltitudeDistance,
  });
  const trackDegrees = $derived(gps?.trackDegrees ?? null);
  const groundSpeedMetersPerSecond = $derived(gps?.groundSpeedMetersPerSecond ?? null);
  const turnRateDegreesPerSecond = $derived(gps?.turnRateDegreesPerSecond ?? null);
  const stale = $derived(gps?.stale ?? true);
  const motion = $derived(
    settings.ownshipDeadReckoning
      ? groundMotion({ groundSpeedMetersPerSecond, trackDegrees, turnRateDegreesPerSecond, stale })
      : null,
  );

  const replaying = $derived(replay !== null);
  const replayRuns = $derived(replay?.playback === 'playing' && replay.seek === null);
  const fastReplay = $derived(replayRuns && replay !== null && replay.speed > 1);
  /** The symbol stays at the received position, because the replay is paused, seeks, or is too fast. */
  const held = $derived(replaying && (!replayRuns || fastReplay));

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

  /** The labels of the task have the names of these places already. */
  const unlabeledPlaces = $derived.by(() => {
    if (!showTaskLabels) return undefined;
    // A free point hides no label. During its drag, each new place would load all labels again.
    return routeCoordinates(taskPoints.filter(({ target }) => target.type === 'waypoint'));
  });

  // The debug props of `MapLibre` ignore their initial values.
  $effect(() => {
    if (!map) return;
    let { developerMode } = settings;
    map.showTileBoundaries = developerMode && settings.tileBoundaries;
    map.showCollisionBoxes = developerMode && settings.collisionBoxes;
    map.showPadding = developerMode && settings.mapPadding;
    map.showOverdrawInspector = developerMode && settings.overdraw;
    // A continuous redraw prevents the first `idle` event. Without this event, labels never
    // fade, and the map places all labels again in each frame.
    map.repaint = idleReached && developerMode && settings.continuousRedraw;
  });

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

  /** MapLibre prints no errors itself while the map has a listener for them. */
  function handleError(event: MapEventType['error']) {
    let origin = '';
    if ('sourceId' in event) {
      if (event.sourceId === 'waypoints') mapState.waypointSourceStatus = 'failed';
      origin = ` in source ${event.sourceId}`;
    }
    // Some messages, such as those of image decoding errors, do not identify the tile.
    if ('tile' in event) origin += `, tile ${(event.tile as Tile).tileID.canonical}`;
    // Errors from the MapLibre worker lose their text when a log converts the object to a string.
    console.warn(`Map error${origin}: ${event.error.message}`);
  }

  const ownshipFollower = createOwnshipFollower({
    mapState: () => mapState,
    position: () => position,
    trackDegrees: () => trackDegrees,
    motion: () => motion,
    held: () => held,
    fastReplay: () => fastReplay,
    idleReached: () => idleReached,
  });
  const displayed = $derived(ownshipFollower.displayed);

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

  function resumeFollowing() {
    mapState.followMode = true;
  }

  function inspectMapPosition(event: MapMouseEvent) {
    if (weatherOpen || mapState.tapHandler?.(event)) return;
    let { lat: latitudeDegrees, lng: longitudeDegrees } = event.lngLat;
    onInspect?.({ latitudeDegrees, longitudeDegrees }, event.target.getZoom());
  }
</script>

<div class="map-container">
  <MapLibre
    inlineStyle="height: 100%; width: 100%"
    style={mapStyle}
    minZoom={MIN_ZOOM}
    {...testMode ? { fadeDuration: 0 } : {}}
    attributionControl={false}
    autoloadGlobalCss={false}
    bind:map={mapState.map}
    bind:bearing={mapState.bearing}
    bind:center={mapState.center}
    bind:pitch={mapState.pitch}
    bind:zoom={mapState.zoom}
    onsourcedata={handleSourceData}
    onerror={handleError}
    onclick={inspectMapPosition}
    ondragstart={handleDragStart}
    onmoveend={ownshipFollower.requestFrame}
    onload={() => {
      spritesLoaded = true;
    }}
    onidle={() => {
      idleReached = true;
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
          hillshadeDirection={settings.hillshadeDirection}
          wind={instruments.derived?.wind ?? null}
          solarPosition={instruments.solarPosition}
        />
      {/key}
    {/if}
    {#key modeNumber}
      {#if weatherOpen}
        {#if spritesLoaded}
          {let { satellite, rain } = $derived(mapState.weatherImages!)}
          <BackgroundLayer
            id={RAIN_ANCHOR}
            beforeId={weatherBeforeId}
            layout={{ visibility: 'none' }}
          />
          <BackgroundLayer
            id={DISTANCE_CIRCLES_ANCHOR}
            beforeId={weatherBeforeId}
            layout={{ visibility: 'none' }}
          />
          {#if satellite}
            <WeatherImage layer="satellite" image={satellite} beforeId={RAIN_ANCHOR} {testMode} />
          {/if}
          {#if rain}
            <WeatherImage layer="rain" image={rain} beforeId={DISTANCE_CIRCLES_ANCHOR} {testMode} />
          {/if}
          <DistanceCircles
            position={showDistanceCircles ? displayed?.position : undefined}
            unit={units.distance}
            beforeId={weatherBeforeId}
            prominent
            controls={mapState.weatherControls}
          />
          {#if displayed}
            <Ownship position={displayed.position} trackDegrees={displayed.trackDegrees} />
          {/if}
        {/if}
      {:else}
        {#if spritesLoaded}
          <Trail {trail} colorMode={settings.trailColorMode} />
          <TrafficTrail
            {traffic}
            mode={settings.trafficTrailMode}
            ownship={position}
            climbAverageMethod={settings.climbAverageMethod}
            openId={mapState.selectedTraffic?.id}
            wholeFlight={mapState.wholeFlight}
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
          <BackgroundLayer
            id={FLIGHT_MARKS_ANCHOR}
            beforeId="traffic-trail"
            layout={{ visibility: 'none' }}
          />
          <Traffic
            {traffic}
            labelOptions={trafficLabelOptions}
            records={trafficRecords}
            {showHitAreas}
            flightId={mapState.wholeFlight ? mapState.selectedTraffic?.id : undefined}
          />
          <BackgroundLayer
            id={WAYPOINT_ANCHOR}
            beforeId="traffic-fixed"
            layout={{ visibility: 'none' }}
          />
          <TaskRoute
            points={taskPoints}
            zones={taskZones}
            selectedId={mapState.selectedPointId}
            nextId={showTaskLabels ? null : nextTaskPointId}
            previewedId={mapState.previewedPointId}
            zonesOnly={shownRouteInFlight !== null}
            beforeId={NAVIGATION_ANCHOR}
          />
          {#if shownRouteInFlight}
            <RouteInFlight
              route={shownRouteInFlight}
              guidesToTask={navigation?.target.type === 'task'}
              selectedId={mapState.selectedAreaId}
              beforeId={NAVIGATION_ANCHOR}
              largeBeforeId="traffic-fixed"
            />
          {/if}
          {let { selectedTraffic } = $derived(mapState)}
          <SelectedTraffic
            target={selectedTraffic && !traffic.isFromBeforeSeek(selectedTraffic)
              ? selectedTraffic.position
              : undefined}
            ownship={position}
            distanceUnit={units.distance}
          />
          <DistanceCircles
            position={showDistanceCircles ? displayed?.position : undefined}
            unit={units.distance}
            beforeId={TASK_ANCHOR}
            labelsBeforeId="selected-traffic-ring-halo"
          />
          <!--
          The track can go away together with the mode, before the new layers are complete. An `{#if}`
          would then give `undefined` to them.
          -->
          {#each mapState.flightTrack ? [mapState.flightTrack] : [] as track (track)}
            <!-- The names of the places stay readable. The blank test style has no such layer. -->
            <FlightTrack
              {track}
              colored={!importantWarning &&
                selectedTraffic !== undefined &&
                climbsInThermals(selectedTraffic)}
              muted={importantWarning}
              flight={mapState.weglideFlight}
              beforeId={testMode ? TASK_ANCHOR : 'waterway_line_label'}
              marksBeforeId="selected-traffic-line-halo"
            />
          {/each}
          {#if navigation?.position}
            <Navigation
              position={navigation.position}
              ownship={position}
              beforeId={FLIGHT_MARKS_ANCHOR}
            />
          {/if}
          <BackgroundLayer id={TASK_LABEL_ANCHOR} layout={{ visibility: 'none' }} />
          {#if showTaskLabels && taskZones}
            <TaskLabels
              points={taskPoints}
              zones={taskZones}
              distanceUnit={units.distance}
              zoom={mapState.zoom}
              showDots={mapState.showLegDots}
              markedId={mapState.markedPointId}
            />
          {/if}
          {#if displayed}
            <Ownship
              position={displayed.position}
              trackDegrees={displayed.trackDegrees}
              beforeId={TASK_LABEL_ANCHOR}
            />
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
            <Waypoints
              data={waypointData}
              {showHitAreas}
              showLandables={!arrivalsReady}
              {unlabeledPlaces}
              beforeId={WAYPOINT_ANCHOR}
            />
            {#if client && map && mapState.zoom >= MIN_ARRIVAL_ZOOM}
              <Arrivals
                {client}
                {map}
                generation={waypoints.generation}
                altitudeUnit={units.altitude}
                {unlabeledPlaces}
                beforeId={WAYPOINT_ANCHOR}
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
</div>

<style>
  .map-container {
    position: relative;
    width: 100%;
    height: 100%;
  }
</style>
