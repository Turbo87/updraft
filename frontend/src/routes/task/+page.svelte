<!-- The task editor. Its sheet shows above the map, and the map shows the complete task. -->
<script lang="ts">
  import type { FeatureCollection, Point } from 'geojson';
  import type { GeoJSONSource, Map as MapLibreMap, MapMouseEvent } from 'maplibre-gl';
  import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { WaypointFeature, WaypointProperties } from '#lib/waypoints.js';

  import { tick, untrack } from 'svelte';
  import { afterNavigate } from '$app/navigation';

  import { getAppContext } from '#lib/app-context.js';
  import Button from '#lib/Button.svelte';
  import { closeOnBack } from '#lib/close-on-back.svelte.js';
  import ConfirmDialog from '#lib/ConfirmDialog.svelte';
  import { closeControlSheet, recordMapOrigin } from '#lib/control-sheet-history.js';
  import { mapPadding } from '#lib/map-padding.js';
  import { positionCoordinates } from '#lib/map/ownship.js';
  import { routeCoordinates } from '#lib/map/task-route.js';
  import { m } from '#lib/paraglide/messages.js';
  import { releaseCamera, showRoute } from './camera';
  import { findTapTarget } from './map-tap';
  import MapButtons from './MapButtons.svelte';
  import PointSheet from './PointSheet.svelte';
  import TaskSheet from './TaskSheet.svelte';
  import WaypointSearchSheet from './WaypointSearchSheet.svelte';

  const { client, instruments, navigation, mapState, replay, settings, taskEditor, waypoints } =
    getAppContext();
  const task = $derived(navigation.task);
  const points = $derived(taskEditor.points);
  const onSave = $derived(navigation.taskSaveFailed ? save : undefined);
  let saving = $state(false);
  let confirmingStop = $state(false);
  /** The waypoints of the map, or `null` until they are loaded. */
  let loadedWaypoints = $state.raw<WaypointFeature[] | null>(null);
  let loadError = $state(false);
  let retryCount = $state(0);
  const available = $derived.by(() => {
    if (loadError) return 'failed';
    let hasSource = waypoints.current.sources.some(({ type }) => type === 'active');
    return loadedWaypoints ?? (hasSource ? 'loading' : []);
  });

  /** The ID of the point whose details are open. */
  let selectedId = $state<number | null>(null);
  const selected = $derived(points.find(({ id }) => id === selectedId));

  let searching = $state(false);
  let searchSize = $state<SheetSize>('full');

  /** The size of the list and of the details. */
  let size = $state<SheetSize>('half');
  /** The scroll position of the list, which must not change while the details of a point are open. */
  let listScrollTop = $state(0);
  let listHeaderHeight = $state(0);
  /**
   * The screen area that the sheet covers, in CSS pixels from the bottom and the left edge. It is
   * `null` until the sheet has its place, and does not change while the sheet covers the map.
   */
  let covered = $state.raw<{ bottom: number; left: number } | null>(null);
  /** Whether the sheet leaves only a strip of the map, as the full sheet in portrait does. */
  let mapCovered = $state(false);
  /** Whether the pilot moved the map after it showed the complete task. */
  let moved = $state(false);
  /** The zoom from before the editor. */
  let previousZoom = 0;
  /** Changes when the first position arrives, but not when the glider moves. */
  const showsGlider = $derived(points.length === 0 && instruments.current.gps !== null);
  /** The core also publishes the task without a change of the route, such as after a seek. */
  const routeKey = $derived(JSON.stringify(routeCoordinates(points)));

  afterNavigate(recordMapOrigin);

  closeOnBack(() => selected !== undefined, closeDetails);
  closeOnBack(() => searching, closeSearch);
  $effect(() => {
    // A redo brings the point back, and a new point can get the ID of a point that the core
    // rejected or that a replay had.
    if (selectedId === null || selected) return;
    closeSearch();
    closeDetails();
    lockTapPlace();
  });

  /** The time after `lockTapPlace()` for which the place of the last tap is locked, in milliseconds. */
  const TAP_LOCK_MS = 600;
  /** The largest distance between the two taps of a double tap, in CSS pixels. */
  const DOUBLE_TAP_DISTANCE = 32;
  let lockedUntil = 0;
  let lastTap = { x: 0, y: 0 };

  /**
   * Ignores another tap at the place of the last one. Call this when the last tap can move another
   * button below the finger, because a double tap would hit it.
   */
  function lockTapPlace() {
    lockedUntil = performance.now() + TAP_LOCK_MS;
  }

  function dropSecondTap(event: MouseEvent) {
    let { clientX: x, clientY: y } = event;
    let distance = Math.hypot(x - lastTap.x, y - lastTap.y);
    if (performance.now() < lockedUntil && distance < DOUBLE_TAP_DISTANCE) event.stopPropagation();
    lastTap = { x, y };
  }

  $effect(() => {
    let map = mapState.map;
    void waypoints.current.generation;
    void retryCount;
    let active = true;
    loadedWaypoints = null;
    loadError = mapState.waypointSourceStatus === 'failed';
    async function load() {
      let source = map?.getSource<GeoJSONSource>('waypoints');
      if (!source || !map?.isSourceLoaded('waypoints')) return;
      try {
        let data = (await source.getData()) as FeatureCollection<Point, WaypointProperties>;
        if (active) loadedWaypoints = data.features;
      } catch {
        if (active) loadError = true;
      }
    }
    map?.on('sourcedata', load);
    map?.on('styledata', load);
    void load();
    return () => {
      active = false;
      map?.off('sourcedata', load);
      map?.off('styledata', load);
    };
  });

  $effect(() => {
    let map = mapState.map;
    if (!map) return;
    previousZoom = map.getZoom();
    return untrack(() => releaseCamera(map, mapState));
  });

  $effect(() => {
    let map = mapState.map;
    if (!map) return;
    // Only a camera move by the user has an `originalEvent`, except for a single wheel step.
    let move = (event: { type: string; originalEvent?: unknown }) => {
      if (event.originalEvent || event.type === 'wheel') moved = true;
    };
    let resize = () => updateCamera(map);
    map.on('move', move);
    map.on('wheel', move);
    map.on('resize', resize);
    return () => {
      map.off('move', move);
      map.off('wheel', move);
      map.off('resize', resize);
    };
  });

  $effect(() => {
    let map = mapState.map;
    map?.on('click', tapMap);
    return () => void map?.off('click', tapMap);
  });

  $effect(() => {
    let map = mapState.map;
    void [covered, mapCovered];
    if (map) untrack(() => updateCamera(map));
  });
  $effect(() => {
    let map = mapState.map;
    void [routeKey, showsGlider];
    if (map && !moved) untrack(() => updateCamera(map));
  });

  /**
   * Shows the complete task beside the sheet, except after the pilot moved the map. While the sheet
   * covers the map, this does nothing, because `covered` can then be higher than the map above the
   * on-screen keyboard.
   */
  function updateCamera(map: MapLibreMap) {
    if (!covered || mapCovered) return;
    let padding = mapPadding(map, covered);
    if (moved) {
      // The middle of the area stays in the middle, also after a rotation of the device.
      map.easeTo({ padding });
      return;
    }
    let position = instruments.current.gps?.position;
    let ownship = position ? positionCoordinates(position) : null;
    showRoute(map, routeCoordinates(points), { ownship, zoom: previousZoom, padding });
  }

  function setCoveredArea(area: { bottom: number; left: number }) {
    mapCovered = (searching ? searchSize : size) === 'full' && area.left === 0;
    // Another page of the sheet can cover the same area. The camera must then not move.
    if (area.bottom === covered?.bottom && area.left === covered.left) return;
    if (!mapCovered) covered = area;
  }

  function tapMap({ lngLat, target: map }: MapMouseEvent) {
    let target = findTapTarget(lngLat.toArray(), map.getZoom(), points, loadedWaypoints ?? []);
    if (searching) closeSearch();
    if (target && 'indexes' in target) openNextDetails(target.indexes);
    else closeDetails();
  }

  /** Opens the details of the point after the selected one, or of the first of these points. */
  function openNextDetails(indexes: number[]) {
    let selectedPlace = indexes.findIndex((index) => points[index].id === selectedId);
    selectedId = points[indexes[(selectedPlace + 1) % indexes.length]].id;
    if (size !== 'peek') return;
    size = 'half';
    // The sheet can now be below the finger.
    lockTapPlace();
  }

  function closeDetails() {
    selectedId = null;
  }

  /** Opens the search for the selected point, or for a new point without a selected one. */
  function openSearch() {
    searching = true;
    searchSize = 'full';
    lockTapPlace();
  }

  function closeSearch() {
    searching = false;
    lockTapPlace();
  }

  function pick(target: NavigationTarget) {
    if (selected) taskEditor.replace(selected, target);
    else taskEditor.add(target);
    closeSearch();
  }

  function toggleClosed() {
    if (taskEditor.closed) taskEditor.open();
    else taskEditor.close();
    // The second tap of a double tap would take the change back.
    lockTapPlace();
  }

  /** Closes all pages of the sheet and the editor. */
  async function closeEditor() {
    closeSearch();
    closeDetails();
    // `closeControlSheet()` can go back in the history. An open page would stop this navigation.
    await tick();
    await closeControlSheet();
  }

  function retryLoad() {
    let source = mapState.map?.getSource<GeoJSONSource>('waypoints');
    let data = source?.serialize().data;
    if (source && data) void source.setData(data);
    retryCount++;
  }
  function stop() {
    taskEditor.stop();
    confirmingStop = false;
  }
  async function save() {
    saving = true;
    try {
      await client.saveTask();
    } catch (error) {
      console.warn('Could not save the task', error);
    } finally {
      saving = false;
    }
  }
</script>

<svelte:window onclickcapture={dropSecondTap} />

{#if covered}
  <MapButtons
    {covered}
    hidden={mapCovered}
    {taskEditor}
    onShowAll={moved && points.length > 0 ? () => (moved = false) : undefined}
  />
{/if}

{#if searching}
  <WaypointSearchSheet
    {taskEditor}
    replaced={selected}
    waypoints={available}
    onRetry={retryLoad}
    glider={instruments.current.gps?.position ?? null}
    distanceUnit={settings.current.units.distance}
    bind:size={searchSize}
    onCoveredArea={setCoveredArea}
    onPick={pick}
    onBack={closeSearch}
    onClose={closeEditor}
  />
{:else if selected}
  <PointSheet
    point={selected}
    {task}
    {taskEditor}
    isTaskTarget={navigation.current?.target.type === 'task'}
    {onSave}
    {saving}
    bind:size
    showsHistory={mapCovered}
    onCoveredArea={setCoveredArea}
    onReplace={openSearch}
    onBack={closeDetails}
    onClose={closeEditor}
  />
{:else}
  <TaskSheet
    {task}
    {taskEditor}
    distanceUnit={settings.current.units.distance}
    replaying={replay.current !== null}
    {onSave}
    {saving}
    bind:size
    showsHistory={mapCovered}
    bind:scrollTop={listScrollTop}
    bind:expandedHeaderHeight={listHeaderHeight}
    onCoveredArea={setCoveredArea}
    onAdd={openSearch}
    onSelect={(id) => (selectedId = id)}
    onStop={() => (confirmingStop = true)}
    onClose={closeControlSheet}
  >
    {#snippet actions()}
      <div class="actions">
        {#if points.length < 2}
          <Button variant="secondary" onclick={openSearch}>
            <span class="i-mdi-magnify" aria-hidden="true"></span>
            {m.task_add_by_name()}
          </Button>
        {:else}
          <Button variant="secondary" aria-pressed={taskEditor.closed} onclick={toggleClosed}>
            {#if taskEditor.closed}
              <span class="i-mdi-check-circle closed" aria-hidden="true"></span>
              {m.task_closed()}
            {:else}
              <span class="i-mdi-vector-polygon" aria-hidden="true"></span>
              {m.task_close()}
            {/if}
          </Button>
        {/if}
      </div>
    {/snippet}
  </TaskSheet>
{/if}

<ConfirmDialog
  bind:open={confirmingStop}
  title={m.task_stop_confirm_title()}
  description={m.task_stop_hint()}
  cancelLabel={m.cancel()}
  confirmLabel={m.task_stop()}
  onCancel={() => (confirmingStop = false)}
  onConfirm={stop}
/>

<style>
  .actions {
    display: grid;
    gap: var(--space-2);
  }

  .actions span {
    flex-shrink: 0;
    font-size: 1.5rem;
  }

  .closed {
    color: var(--color-success-text);
  }
</style>
