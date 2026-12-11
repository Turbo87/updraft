<!--
@component
Owns the state that the pages of the map sheet share, and controls the map
while the sheet is open.

The layout renders only the page. Each page renders its own `ResizableSheet`,
because a page cannot pass header and action bar snippets to a layout. Pages
get the state from `getMapSheet()`.
-->

<script lang="ts">
  import type { Map as MapLibreMap, PaddingOptions } from 'maplibre-gl';
  import type { Snippet } from 'svelte';
  import type { SheetSize } from '#lib/sheet-sizes.js';

  import { untrack } from 'svelte';
  import { afterNavigate } from '$app/navigation';
  import { page } from '$app/state';
  import { Marker } from 'maplibre-gl';

  import { getAppContext } from '#lib/app-context.js';
  import { recordNavigation } from '#lib/map-sheet-history.svelte.js';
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
  let listScrollTop = $state(0);
  /** Tells whether the user dragged the map after the last selection. */
  let movedSinceSelection = false;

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
  function mapPadding(map: MapLibreMap): PaddingOptions {
    let container = map.getContainer().getBoundingClientRect();
    return {
      top: 0,
      right: 0,
      bottom: Math.max(0, sheetInset.bottom - (window.innerHeight - container.bottom)),
      left: Math.max(0, sheetInset.left - container.left),
    };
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

  afterNavigate(recordNavigation);

  setMapSheet({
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
