<!--
@component
Owns the state that the pages of the map inspector share, and controls the map
while the sheet is open.

The layout renders only the page. Each page renders its own `MapSheet`,
because a page cannot pass header and action bar snippets to a layout. Pages
get the state from `getMapInspector()`.
-->

<script lang="ts">
  import type { LngLatLike, Map as MapLibreMap } from 'maplibre-gl';
  import type { Snippet } from 'svelte';
  import type { AirspaceFeature } from '#lib/airspace.js';
  import type { MapPadding } from '#lib/map-padding.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';

  import { untrack } from 'svelte';
  import { afterNavigate, onNavigate } from '$app/navigation';
  import { page } from '$app/state';
  import { LngLatBounds, Marker } from 'maplibre-gl';

  import { outerRings } from '#lib/airspace-outline.js';
  import { getAppContext } from '#lib/app-context.js';
  import { calculateDistanceAndBearing, closestLongitude } from '#lib/geographic-position.js';
  import { isSelectingPosition, recordNavigation } from '#lib/map-inspector-history.js';
  import { mapPadding, setPaddingInPlace } from '#lib/map-padding.js';
  import { hitRadiusMeters } from '#lib/map/hit-radius.js';
  import { setMapInspector } from './map-inspector';
  import { InspectionArrivals } from './nearby/[latitude]/[longitude]/arrivals.svelte';
  import { MapInspection } from './nearby/[latitude]/[longitude]/inspection.svelte';
  import { parseNearbyRouteCoordinates } from './nearby/[latitude]/[longitude]/params';
  import { PositionInspector } from './nearby/[latitude]/[longitude]/position-inspection.svelte';

  /** The space between a fitted airspace and the edges of the visible map area, in CSS pixels. */
  const AIRSPACE_MARGIN: MapPadding = { top: 32, right: 32, bottom: 32, left: 32 };
  /**
   * The space between fitted gliders and the edges of the visible map area, in CSS pixels. It
   * contains their symbols and labels, and the menu button at the top.
   */
  const TRAFFIC_MARGIN: MapPadding = { top: 124, right: 64, bottom: 64, left: 64 };
  /**
   * The largest zoom of a fit. It keeps the surroundings of a small airspace visible, and flying
   * gliders stay in view for some time.
   */
  const FIT_MAX_ZOOM = 12;
  /** The camera shows only a target farther away, because both gliders would need a low zoom. */
  const MAX_BOTH_GLIDERS_METERS = 60_000;

  type Camera = { center: LngLatLike; zoom: number };

  type Props = {
    children: Snippet;
  };

  let { children }: Props = $props();

  const app = getAppContext();
  const { client, airspace, instruments, mapState, traffic, waypoints } = app;
  let lastPositionKey: string | null = null;
  /**
   * The coordinates of the last nearby route as text, so that equal positions
   * compare as equal. The details have no coordinates and keep the last ones.
   */
  const positionKey = $derived.by(() => {
    let { latitude, longitude } = page.params;
    if (latitude !== undefined && longitude !== undefined) {
      lastPositionKey = `${latitude}/${longitude}`;
    }
    return lastPositionKey;
  });
  const selectedPosition = $derived.by(() => {
    let [latitude, longitude] = positionKey?.split('/') ?? [];
    return parseNearbyRouteCoordinates(latitude, longitude);
  });
  /**
   * The search radius around the selected position in meters, or `undefined`
   * without a map. It uses the zoom at the time of the selection, so a later
   * zoom keeps the results. The end of open details restores an earlier zoom
   * before the new position arrives, so a map tap records its zoom.
   */
  const selectedRadius = $derived.by(() => {
    let map = mapState.map;
    if (!map || !selectedPosition) return undefined;
    // The open details have another page state, but must not change the results.
    let zoom = untrack(() => page.state.tapZoom) ?? map.getZoom();
    return hitRadiusMeters(selectedPosition.latitudeDegrees, zoom);
  });
  const positionInspector = new PositionInspector({
    client,
    position: () => selectedPosition,
    instruments: () => instruments.current,
  });
  const inspection = new MapInspection({
    client,
    position: () => selectedPosition,
    hitRadiusMeters: () => selectedRadius,
    groundElevation: () => positionInspector.current?.terrainElevationMeters,
    modeNumber: () => app.modeNumber,
    airspace,
    waypoints,
    traffic,
  });
  const arrivals = new InspectionArrivals({
    client,
    waypoints: () => inspection.waypoints,
    generation: () => waypoints.current.generation,
  });

  /**
   * Identifies the loaded airspace or traffic target with open details, or `undefined` without one.
   * It stays the same while a traffic target moves.
   */
  const openObject = $derived(mapState.selectedAirspace ?? mapState.selectedTraffic?.id);

  /** A traffic target moves, so the selected position does not show where it is. */
  const trafficOpen = $derived(page.route.id === '/(map-inspector)/traffic/[id]');

  let size = $state<SheetSize>('half');
  /** The screen area that the sheet covers, in CSS pixels from the bottom and the left edge. */
  let sheetInset = $state.raw({ bottom: 0, left: 0 });
  /**
   * Tells whether the sheet covers almost all of the map, as at full size in
   * portrait. In landscape, the sheet covers only the left side of the map.
   */
  const mapCovered = $derived(size === 'full' && sheetInset.left === 0);
  let listScrollTop = $state(0);
  let listExpandedHeaderHeight = $state(0);
  /** Tells whether the user dragged the map after the last selection. */
  let movedSinceSelection = false;
  /** The camera before the details opened, or `null` while none are loaded. */
  let cameraBeforeDetails: Camera | null = null;
  /** The camera at the end of the running animation that restores it, or `null` without one. */
  let restoring: Camera | null = null;
  /** Tells whether the last navigation goes to the map. An effect cleanup reads the old `page`. */
  let closingToMap = false;
  /** Tells whether the user moved the map in any way after the details opened. */
  let movedSinceDetails = false;

  /**
   * Ignores an equal inset. Each page has its own sheet, which always reports
   * its inset, and a new inset moves the camera.
   */
  function setInset(inset: { bottom: number; left: number }) {
    if (inset.bottom !== sheetInset.bottom || inset.left !== sheetInset.left) sheetInset = inset;
  }

  /**
   * Shows the whole airspace in the visible map area.
   *
   * An airspace that is too large for the minimum zoom shows around the
   * selected position, or around its center without a selected position.
   */
  function fitAirspace(map: MapLibreMap, airspace: AirspaceFeature) {
    let points = outerRings(airspace.geometry)?.flat();
    if (!points) return;
    let bounds = new LngLatBounds();
    for (let [longitude, latitude] of points) bounds.extend([longitude, latitude]);
    fitBounds(map, bounds, AIRSPACE_MARGIN, selectedPosition);
  }

  /**
   * Shows a traffic target and the ownship in the visible map area.
   *
   * Without an ownship position or with a distant target, it shows only the target.
   */
  function fitTraffic(map: MapLibreMap, target: LatLon) {
    let { latitudeDegrees, longitudeDegrees } = target;
    let bounds = new LngLatBounds().extend([longitudeDegrees, latitudeDegrees]);
    let ownship = instruments.current.gps?.position;
    if (
      ownship &&
      calculateDistanceAndBearing(ownship, target).distanceMeters <= MAX_BOTH_GLIDERS_METERS
    ) {
      let longitude = closestLongitude(ownship.longitudeDegrees, longitudeDegrees);
      bounds.extend([longitude, ownship.latitudeDegrees]);
    }
    fitBounds(map, bounds, TRAFFIC_MARGIN);
  }

  /**
   * Shows the airspace or the traffic target with open details. The map stays in place for a target
   * from before a seek, because its position is from another time of the replay.
   */
  function fitDetails(map: MapLibreMap) {
    let { selectedAirspace, selectedTraffic } = mapState;
    if (selectedAirspace) fitAirspace(map, selectedAirspace);
    else if (selectedTraffic && traffic.isFromBeforeSeek(selectedTraffic)) {
      setPaddingInPlace(map, mapPadding(map, sheetInset));
    } else if (selectedTraffic) fitTraffic(map, selectedTraffic.position);
  }

  /**
   * Shows `bounds` with a margin in the visible map area. Bounds that are too large for the minimum
   * zoom show around `fallbackCenter`, or around their center without it.
   */
  function fitBounds(
    map: MapLibreMap,
    bounds: LngLatBounds,
    margin: MapPadding,
    fallbackCenter: LatLon | null = null,
  ) {
    let padding = mapPadding(map, sheetInset);
    let camera = map.cameraForBounds(bounds, {
      bearing: map.getBearing(),
      maxZoom: FIT_MAX_ZOOM,
      absolutePadding: true,
      padding: {
        top: padding.top + margin.top,
        right: padding.right + margin.right,
        bottom: padding.bottom + margin.bottom,
        left: padding.left + margin.left,
      },
    });
    // Without space for the margins, no camera fits the bounds.
    if (camera?.zoom === undefined) return;

    let tooLarge = camera.zoom < map.getMinZoom();
    map.easeTo({
      center:
        tooLarge && fallbackCenter
          ? [fallbackCenter.longitudeDegrees, fallbackCenter.latitudeDegrees]
          : camera.center,
      zoom: camera.zoom,
      // The padding does not contain the margin, so uneven margins move the center.
      offset: [(margin.left - margin.right) / 2, (margin.top - margin.bottom) / 2],
      padding,
    });
  }

  /** Animates the map to a camera from before the details. */
  function restoreCamera(map: MapLibreMap, camera: Camera, padding = map.getPadding()) {
    map.easeTo({ ...camera, padding });
    // An animation that a new one replaces has already sent its `moveend`.
    restoring = camera;
    map.once('moveend', () => (restoring = null));
  }

  $effect.pre(() => untrack(() => mapState.suspendFollow()));

  // Each selected position moves the camera to it.
  // A new position while the sheet is at peek opens the sheet at half.
  $effect.pre(() => {
    let map = mapState.map;
    let position = selectedPosition;
    if (!map || !position) return;
    untrack(() => {
      movedSinceSelection = false;
      if (size === 'peek') size = 'half';
      let center: LngLatLike = [position.longitudeDegrees, position.latitudeDegrees];
      map.jumpTo({ center, zoom: restoring?.zoom, padding: mapPadding(map, sheetInset) });
      // The open details end after this effect and restore the camera.
      if (cameraBeforeDetails) cameraBeforeDetails.center = center;
    });
  });

  // The airspace can load after its details open, so a move before that also counts.
  $effect.pre(() => {
    if (page.params.id !== undefined) movedSinceDetails = false;
  });

  // Fits the camera to the airspace or the traffic when the details open, and restores the camera
  // when they close.
  $effect(() => {
    let map = mapState.map;
    if (!map || !openObject) return;
    untrack(() => {
      cameraBeforeDetails = restoring ?? { center: map.getCenter(), zoom: map.getZoom() };
      if (!mapCovered && !movedSinceDetails) fitDetails(map);
    });
    return () => {
      if (movedSinceDetails) movedSinceSelection = true;
      else if (cameraBeforeDetails) {
        // The selected position stops an animation.
        if (isSelectingPosition()) map.jumpTo(cameraBeforeDetails);
        else restoreCamera(map, cameraBeforeDetails);
      }
      cameraBeforeDetails = null;
    };
  });

  // A new sheet inset fits the open airspace or the open traffic target again.
  // Without one, it keeps the selected position in the middle of the visible map
  // area. While the sheet covers almost all of the map, the camera stays.
  $effect(() => {
    let map = mapState.map;
    void sheetInset;
    if (!map || mapCovered) return;
    untrack(() => {
      if (openObject) {
        if (movedSinceDetails) setPaddingInPlace(map, mapPadding(map, sheetInset));
        else fitDetails(map);
        return;
      }
      if (restoring) {
        restoreCamera(map, restoring, mapPadding(map, sheetInset));
        return;
      }
      let position = selectedPosition;
      map.easeTo({
        padding: mapPadding(map, sheetInset),
        ...(position &&
          !movedSinceSelection && {
            center: [position.longitudeDegrees, position.latitudeDegrees] as [number, number],
          }),
      });
    });
  });

  $effect(() => {
    let map = mapState.map;
    if (!map) return;
    // Only a camera move by the user has an `originalEvent`.
    let drag = (event: { originalEvent?: unknown }) => {
      if (event.originalEvent) movedSinceSelection = true;
    };
    let move = (event: { originalEvent?: unknown }) => {
      if (event.originalEvent) movedSinceDetails = true;
    };
    map.on('dragstart', drag);
    map.on('move', move);
    // The zoom of a single wheel step has no `originalEvent`.
    map.on('wheel', move);
    return () => {
      map.off('dragstart', drag);
      map.off('move', move);
      map.off('wheel', move);
      let camera = restoring;
      // A return to the ownship would stop an animation of the padding.
      setPaddingInPlace(map, { top: 0, right: 0, bottom: 0, left: 0 });
      if (!camera) return;
      if (closingToMap) {
        map.easeTo(camera);
        mapState.returnZoom = camera.zoom;
      } else {
        // The map inspector can open again before an animation ends.
        map.jumpTo(camera);
      }
    };
  });

  // Marks the selected position on the map, except while the traffic details are open.
  $effect(() => {
    let map = mapState.map;
    let position = selectedPosition;
    if (!map || !position || trafficOpen) return;
    let element = document.createElement('div');
    element.className = 'selection-marker';
    let marker = new Marker({ element })
      .setLngLat([position.longitudeDegrees, position.latitudeDegrees])
      .addTo(map);
    return () => marker.remove();
  });

  onNavigate(({ to }) => {
    closingToMap = to?.route.id === '/';
  });
  afterNavigate(recordNavigation);

  setMapInspector({
    get size() {
      return size;
    },
    set size(value) {
      size = value;
    },
    get listScrollTop() {
      return listScrollTop;
    },
    set listScrollTop(value) {
      listScrollTop = value;
    },
    get listExpandedHeaderHeight() {
      return listExpandedHeaderHeight;
    },
    set listExpandedHeaderHeight(value) {
      listExpandedHeaderHeight = value;
    },
    get position() {
      return selectedPosition;
    },
    positionInspector,
    inspection,
    arrivals,
    setInset,
  });
</script>

{@render children()}

<style>
  /* The marker lets map taps through, so that a tap on it selects its position again. */
  :global(.selection-marker) {
    width: 34px;
    height: 34px;
    border: 3px solid white;
    border-radius: 50%;
    background:
      radial-gradient(circle, rgb(192 38 211) 0 5px, transparent 6px), rgb(192 38 211 / 18%);
    box-shadow:
      0 0 0 2px rgb(192 38 211),
      0 2px 6px rgb(0 0 0 / 35%);
    pointer-events: none;
  }
</style>
