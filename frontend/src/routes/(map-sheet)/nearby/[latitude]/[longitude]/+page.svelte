<script module lang="ts">
  // Detail pages unmount the inspection, so the origin outlives this component.
  let openedFromMap = false;

  /** The routes that the inspection links to, and the inspection itself for a new selection. */
  const INSPECTION_ROUTES = new Set([
    '/(map-sheet)/nearby/[latitude]/[longitude]',
    '/airspaces/[id]',
    '/traffic/[id]',
    '/waypoints/[id]',
  ]);
</script>

<script lang="ts">
  import type { Map as MapLibreMap, PaddingOptions } from 'maplibre-gl';
  import type { SheetSize } from '#lib/sheet-sizes.js';

  import { untrack } from 'svelte';
  import { afterNavigate, goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { Marker } from 'maplibre-gl';

  import { getAppContext } from '#lib/app-context.js';
  import Button from '#lib/Button.svelte';
  import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import PinTargetButton from '#lib/PinTargetButton.svelte';
  import ResizableSheet from '#lib/ResizableSheet.svelte';
  import { InspectionArrivals } from './arrivals.svelte';
  import { MapInspection } from './inspection.svelte';
  import InspectorHeader from './InspectorHeader.svelte';
  import InspectorResults from './InspectorResults.svelte';
  import { parseNearbyRouteCoordinates } from './params';
  import { PositionInspector } from './position-inspection.svelte';

  const { client, airspace, instruments, mapState, settings, traffic, waypoints } = getAppContext();
  const selectedPosition = $derived(
    parseNearbyRouteCoordinates(page.params.latitude, page.params.longitude),
  );
  const positionKey = $derived(
    selectedPosition && `${selectedPosition.latitudeDegrees}/${selectedPosition.longitudeDegrees}`,
  );
  /** The selected position that the map shows after the camera moved to it. */
  let shownPositionKey = $state<string | null>(null);
  /** The map for the hit queries. MapLibre queries only find features on the visible canvas. */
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

  /** Converts the sheet inset to map padding, so that the visible map area excludes the sheet. */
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

  let error = $state(false);
  let busy = $state(false);
  async function navigate() {
    if (!selectedPosition) return;
    busy = true;
    error = false;
    try {
      if (await client.setNavigationTarget({ type: 'mapPosition', ...selectedPosition })) {
        await returnToMap();
      } else {
        error = true;
      }
    } catch {
      error = true;
    } finally {
      busy = false;
    }
  }

  afterNavigate(({ from, type }) => {
    let route = from?.route.id ?? null;
    if (type === 'enter') openedFromMap = false;
    else if (route === '/') openedFromMap = true;
    else if (route === null || !INSPECTION_ROUTES.has(route)) openedFromMap = false;
  });

  /**
   * Returns to the map without a new history entry, so that Back does not open
   * the inspection again. After a map selection, the map entry is the previous
   * entry. Otherwise, the map replaces the inspection entry.
   */
  async function returnToMap() {
    if (openedFromMap) history.back();
    else await goto(resolve('/'), { replaceState: true });
  }

  function close() {
    void returnToMap();
  }

  const locale = $derived(settings.current.locale ?? getLocale());
  const ownship = $derived.by(() => {
    let position = instruments.current.gps?.position;
    if (!selectedPosition || !position) return null;
    return calculateDistanceAndBearing(position, selectedPosition);
  });
</script>

<ResizableSheet
  label={m.nearby_heading()}
  bind:size
  onCoveredArea={(inset) => (sheetInset = inset)}
  actions={selectedPosition ? actions : undefined}
>
  {#snippet header({ compact }: { compact: boolean })}
    {#if selectedPosition}
      <InspectorHeader
        {ownship}
        inspection={positionInspector.current}
        units={settings.current.units}
        {compact}
        onClose={close}
      />
    {:else}
      <div class="invalid-header">
        <IconButton icon="i-mdi-close" label={m.back_to_map()} variant="plain" onclick={close} />
      </div>
    {/if}
  {/snippet}
  {#if selectedPosition}
    <InspectorResults
      position={selectedPosition}
      waypoints={inspection.waypoints}
      arrivals={arrivals.current}
      airspaces={inspection.airspaces}
      traffic={inspection.traffic}
      {locale}
      ownship={instruments.current.gps}
      units={settings.current.units}
      climbAverageMethod={settings.current.climbAverageMethod}
    />
  {:else}
    <p class="invalid" role="alert">{m.invalid_inspection()}</p>
  {/if}
</ResizableSheet>

{#snippet actions()}
  {#if error}<p class="error" role="alert">{m.navigation_failed()}</p>{/if}
  {#if selectedPosition}
    <div class="action-row">
      <Button class="navigate" loading={busy} onclick={navigate}>
        <span aria-hidden="true" class="i-mdi-navigation-variant"></span>
        {m.navigation_here()}
      </Button>
      <PinTargetButton
        iconOnly
        variant="secondary"
        target={{ type: 'mapPosition', ...selectedPosition }}
      />
    </div>
  {/if}
{/snippet}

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

  .invalid-header {
    display: flex;
    justify-content: flex-end;
    padding: 0 var(--space-2) var(--space-2);
  }

  .invalid {
    margin: 0;
    padding: var(--space-5) var(--space-4);
    font: var(--text-body);
  }

  .error {
    margin: 0 0 var(--space-2);
    color: var(--color-error-text);
    font: var(--text-caption);
  }

  .action-row {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .action-row :global(.navigate) {
    flex: 1;
  }
</style>
