<!--
@component
Owns the state that the pages of the map sheet share, and controls the map
while the sheet is open.

The layout renders only the page. Each page renders its own `ResizableSheet`,
because a page cannot pass header and action bar snippets to a layout. Pages
get the state from `getMapSheet()`.
-->

<script module lang="ts">
  /**
   * Tells whether the map inspector opened from the map.
   *
   * Full-screen detail pages unmount the layout, so this value outlives the component.
   */
  let openedFromMap = false;

  /**
   * The routes that keep `openedFromMap` when the user goes from them to the map inspector.
   *
   * A detail page leads back to the map inspector. The map inspector leads to
   * itself for a new selection.
   */
  const INSPECTION_ROUTES = new Set([
    '/(map-sheet)/nearby/[latitude]/[longitude]',
    '/(map-sheet)/airspaces/[id]',
    '/traffic/[id]',
    '/waypoints/[id]',
  ]);
</script>

<script lang="ts">
  import type { Map as MapLibreMap, PaddingOptions } from 'maplibre-gl';
  import type { Snippet } from 'svelte';
  import type { SheetSize } from '#lib/sheet-sizes.js';

  import { untrack } from 'svelte';
  import { afterNavigate, goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { Marker } from 'maplibre-gl';

  import { getAppContext } from '#lib/app-context.js';
  import { setMapSheet } from './map-sheet';
  import { InspectionArrivals } from './nearby/[latitude]/[longitude]/arrivals.svelte';
  import { MapInspection } from './nearby/[latitude]/[longitude]/inspection.svelte';
  import { parseNearbyRouteCoordinates } from './nearby/[latitude]/[longitude]/params';
  import { PositionInspector } from './nearby/[latitude]/[longitude]/position-inspection.svelte';

  type Props = {
    children: Snippet;
  };

  let { children }: Props = $props();

  const { client, airspace, instruments, mapState, traffic, waypoints } = getAppContext();
  const selectedPosition = $derived(
    parseNearbyRouteCoordinates(page.params.latitude, page.params.longitude),
  );
  /** The selected position as text, so that equal positions compare as equal. */
  const positionKey = $derived(
    selectedPosition && `${selectedPosition.latitudeDegrees}/${selectedPosition.longitudeDegrees}`,
  );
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
  let sheetInset = $state({ bottom: 0, left: 0 });
  /** Tells whether the user dragged the map after the last selection. */
  let movedSinceSelection = false;

  /**
   * Converts the sheet inset to map padding in CSS pixels, so that the visible
   * map area excludes the sheet.
   *
   * The inset counts from the screen edges, but the padding counts from the
   * edges of the map container.
   */
  function mapPadding(map: MapLibreMap): PaddingOptions {
    let container = map.getContainer().getBoundingClientRect();
    return {
      top: 0,
      right: 0,
      bottom: Math.max(0, sheetInset.bottom - (window.innerHeight - container.bottom)),
      left: Math.max(0, sheetInset.left - container.left),
    };
  }

  // Each selected position suspends follow mode and moves the camera to it.
  // A new position while the sheet is at peek opens the sheet at half.
  $effect.pre(() => {
    let map = mapState.map;
    let position = selectedPosition;
    let key = positionKey;
    if (!map || !position) return;
    untrack(() => {
      mapState.suspendFollow();
      movedSinceSelection = false;
      if (size === 'peek') size = 'half';
      map.jumpTo({
        center: [position.longitudeDegrees, position.latitudeDegrees],
        padding: mapPadding(map),
      });
    });
    let show = () => (shownPositionKey = key);
    map.once('idle', show);
    return () => map.off('idle', show);
  });

  // A new sheet size keeps the selected position in the middle of the visible map area.
  // At full size, the sheet covers almost all of the map, so the camera stays.
  $effect(() => {
    let map = mapState.map;
    void sheetInset;
    if (!map || size === 'full') return;
    untrack(() => {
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
    map.on('dragstart', drag);
    return () => {
      map.off('dragstart', drag);
      // Removes the padding without a visible camera move. A return to the
      // ownship would stop an animation.
      let canvas = map.getCanvas();
      map.jumpTo({
        center: map.unproject([canvas.clientWidth / 2, canvas.clientHeight / 2]),
        padding: { top: 0, right: 0, bottom: 0, left: 0 },
      });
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

  afterNavigate(({ from, type }) => {
    let route = from?.route.id ?? null;
    // The first page load can be a reload or a direct URL, so the origin is unknown.
    if (type === 'enter') openedFromMap = false;
    else if (route === '/') openedFromMap = true;
    else if (route === null || !INSPECTION_ROUTES.has(route)) openedFromMap = false;
  });

  /**
   * Returns to the map without a new history entry, so that Back does not open
   * the map inspector again. If the map inspector opened from the map, the map
   * is the previous history entry. Otherwise, the map replaces the current
   * entry.
   *
   * After `history.back()`, the promise resolves before the navigation ends.
   */
  async function returnToMap() {
    if (openedFromMap) history.back();
    else await goto(resolve('/'), { replaceState: true });
  }

  setMapSheet({
    get size() {
      return size;
    },
    set size(value) {
      size = value;
    },
    get position() {
      return selectedPosition;
    },
    positionInspector,
    inspection,
    arrivals,
    setInset: (inset) => (sheetInset = inset),
    returnToMap,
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
