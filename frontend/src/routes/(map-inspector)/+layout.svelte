<!--
@component
Owns the state that the pages of the map inspector share, and controls the map
while the sheet is open.

The layout renders only the page. Each page renders its own `ResizableSheet`,
because a page cannot pass header and action bar snippets to a layout. Pages
get the state from `getMapInspector()`.
-->

<script lang="ts">
  import type { LngLatLike, Map as MapLibreMap } from 'maplibre-gl';
  import type { Snippet } from 'svelte';
  import type { AirspaceFeature } from '#lib/airspace.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';

  import { untrack } from 'svelte';
  import { afterNavigate, onNavigate } from '$app/navigation';
  import { page } from '$app/state';
  import { LngLatBounds, Marker } from 'maplibre-gl';

  import { outerRings } from '#lib/airspace-outline.js';
  import { getAppContext } from '#lib/app-context.js';
  import { isSelectingPosition, recordNavigation } from '#lib/map-inspector-history.svelte.js';
  import { setMapInspector } from './map-inspector';
  import { InspectionArrivals } from './nearby/[latitude]/[longitude]/arrivals.svelte';
  import { MapInspection } from './nearby/[latitude]/[longitude]/inspection.svelte';
  import { parseNearbyRouteCoordinates } from './nearby/[latitude]/[longitude]/params';
  import { PositionInspector } from './nearby/[latitude]/[longitude]/position-inspection.svelte';

  /** The space between a fitted airspace and the edge of the visible map area, in CSS pixels. */
  const FIT_MARGIN = 32;
  /** The largest zoom of a fit. It keeps the surroundings of a small airspace visible. */
  const FIT_MAX_ZOOM = 12;

  /** Space at the edges of the map container, in CSS pixels. */
  type Padding = Record<'top' | 'right' | 'bottom' | 'left', number>;

  type Camera = { center: LngLatLike; zoom: number };

  type Props = {
    children: Snippet;
  };

  let { children }: Props = $props();

  const { client, airspace, instruments, mapState, traffic, waypoints } = getAppContext();
  let lastPositionKey: string | null = null;
  /**
   * The coordinates of the last nearby route as text, so that equal positions
   * compare as equal. The airspace details have no coordinates and keep the
   * last ones.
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
  /** The `positionKey` of the last position that the map showed after a camera move. */
  let shownPositionKey = $state<string | null>(null);
  /**
   * The map for the hit queries, or `undefined` until it shows the selected position.
   *
   * MapLibre queries find only features on the visible canvas.
   */
  const queryMap = $derived(shownPositionKey === positionKey ? mapState.map : undefined);
  const positionInspector = new PositionInspector({
    client,
    position: () => selectedPosition,
    instruments: () => instruments.current,
  });
  const inspection = new MapInspection({
    map: () => queryMap,
    position: () => selectedPosition,
    groundElevation: () => positionInspector.current?.terrainElevationMeters,
    airspace,
    waypoints,
    waypointSourceStatus: () => mapState.waypointSourceStatus,
    traffic,
  });
  const arrivals = new InspectionArrivals({
    client,
    waypoints: () => inspection.waypoints,
    generation: () => waypoints.current.generation,
  });

  let size = $state<SheetSize>('half');
  /** The screen area that the sheet covers, in CSS pixels from the bottom and the left edge. */
  let sheetInset = $state.raw({ bottom: 0, left: 0 });
  /**
   * Tells whether the sheet covers almost all of the map, as at full size in
   * portrait. In landscape, the sheet covers only the left side of the map.
   */
  const mapCovered = $derived(size === 'full' && sheetInset.left === 0);
  let listScrollTop = $state(0);
  /** Tells whether the user dragged the map after the last selection. */
  let movedSinceSelection = false;
  /** The camera before the airspace details opened, or `null` while none are loaded. */
  let cameraBeforeDetails: Camera | null = null;
  /** The camera at the end of the running animation that restores it, or `null` without one. */
  let restoring: Camera | null = null;
  /** Tells whether the last navigation goes to the map. An effect cleanup reads the old `page`. */
  let closingToMap = false;
  /** Tells whether the user moved the map in any way after the airspace details opened. */
  let movedSinceDetails = false;

  /**
   * Ignores an equal inset. Each page has its own sheet, which always reports
   * its inset, and a new inset moves the camera.
   */
  function setInset(inset: { bottom: number; left: number }) {
    if (inset.bottom !== sheetInset.bottom || inset.left !== sheetInset.left) sheetInset = inset;
  }

  /**
   * Converts the sheet inset to map padding in CSS pixels, so that the visible
   * map area excludes the sheet.
   *
   * The inset counts from the screen edges, but the padding counts from the
   * edges of the map container.
   */
  function mapPadding(map: MapLibreMap): Padding {
    let container = map.getContainer().getBoundingClientRect();
    return {
      top: 0,
      right: 0,
      bottom: Math.max(0, sheetInset.bottom - (window.innerHeight - container.bottom)),
      left: Math.max(0, sheetInset.left - container.left),
    };
  }

  /** Sets the map padding without a visible camera move. */
  function setPaddingInPlace(map: MapLibreMap, padding: Padding) {
    let { left, right, top, bottom } = padding;
    let canvas = map.getCanvas();
    map.jumpTo({
      center: map.unproject([
        (left + canvas.clientWidth - right) / 2,
        (top + canvas.clientHeight - bottom) / 2,
      ]),
      padding,
    });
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

    let padding = mapPadding(map);
    let camera = map.cameraForBounds(bounds, {
      bearing: map.getBearing(),
      maxZoom: FIT_MAX_ZOOM,
      absolutePadding: true,
      padding: {
        top: padding.top + FIT_MARGIN,
        right: padding.right + FIT_MARGIN,
        bottom: padding.bottom + FIT_MARGIN,
        left: padding.left + FIT_MARGIN,
      },
    });
    // Without space for the margins, no camera fits the airspace.
    if (camera?.zoom === undefined) return;

    let tooLarge = camera.zoom < map.getMinZoom();
    map.easeTo({
      center:
        tooLarge && selectedPosition
          ? [selectedPosition.longitudeDegrees, selectedPosition.latitudeDegrees]
          : camera.center,
      zoom: camera.zoom,
      padding,
    });
  }

  /** Animates the map to a camera from before the airspace details. */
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
    let key = positionKey;
    if (!map || !position) return;
    untrack(() => {
      movedSinceSelection = false;
      if (size === 'peek') size = 'half';
      let center: LngLatLike = [position.longitudeDegrees, position.latitudeDegrees];
      map.jumpTo({ center, zoom: restoring?.zoom, padding: mapPadding(map) });
      // The open details end after this effect and restore the camera.
      if (cameraBeforeDetails) cameraBeforeDetails.center = center;
    });
    // The first frame after the jump shows the position. Tiles that it lacks
    // are loading then, and the queries wait for their own sources.
    let show = () => (shownPositionKey = key);
    map.once('render', show);
    return () => map.off('render', show);
  });

  // Fits the camera to the airspace when its details open, and restores the camera when they close.
  $effect(() => {
    let map = mapState.map;
    let airspace = mapState.selectedAirspace;
    if (!map || !airspace) return;
    untrack(() => {
      cameraBeforeDetails = restoring ?? { center: map.getCenter(), zoom: map.getZoom() };
      movedSinceDetails = false;
      if (!mapCovered) fitAirspace(map, airspace);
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

  // A new sheet inset fits the open airspace again. Without one, it keeps the
  // selected position in the middle of the visible map area.
  // While the sheet covers almost all of the map, the camera stays.
  $effect(() => {
    let map = mapState.map;
    void sheetInset;
    if (!map || mapCovered) return;
    untrack(() => {
      let airspace = mapState.selectedAirspace;
      if (airspace) {
        if (movedSinceDetails) setPaddingInPlace(map, mapPadding(map));
        else fitAirspace(map, airspace);
        return;
      }
      if (restoring) {
        restoreCamera(map, restoring, mapPadding(map));
        return;
      }
      let position = selectedPosition;
      map.easeTo({
        padding: mapPadding(map),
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

  // Marks the selected position on the map.
  $effect(() => {
    let map = mapState.map;
    let position = selectedPosition;
    if (!map || !position) return;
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
