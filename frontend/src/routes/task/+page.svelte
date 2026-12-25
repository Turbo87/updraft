<!-- The task editor. Its sheet shows above the map, and the map shows the complete task. -->
<script lang="ts">
  import type { FeatureCollection, Point } from 'geojson';
  import type { GeoJSONSource, Map as MapLibreMap } from 'maplibre-gl';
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
  import MapOverlayControl from '#lib/MapOverlayControl.svelte';
  import NavigateButton from '#lib/NavigateButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { releaseCamera, showRoute } from './camera';
  import PointSheet from './PointSheet.svelte';
  import TaskSheet from './TaskSheet.svelte';

  const { client, instruments, navigation, mapState, replay, settings, taskEditor, waypoints } =
    getAppContext();
  const task = $derived(navigation.task);
  const points = $derived(taskEditor.points);
  const onSave = $derived(navigation.taskSaveFailed ? save : undefined);
  let available = $state.raw<WaypointFeature[]>([]);
  let saving = $state(false);
  let confirmingStop = $state(false);
  let loadError = $state(false);
  let retryCount = $state(0);

  /** The ID of the point whose details are open. */
  let selectedId = $state<number | null>(null);
  const selected = $derived(points.find(({ id }) => id === selectedId));

  let size = $state<SheetSize>('half');
  /** The scroll position of the list, which must not change while the details of a point are open. */
  let listScrollTop = $state(0);
  let listHeaderHeight = $state(0);
  /**
   * The screen area that the sheet covers, in CSS pixels from the bottom and the left edge. It is
   * `null` until the sheet has its place, and does not change while the sheet covers the map.
   */
  let covered = $state.raw<{ bottom: number; left: number } | null>(null);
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
  $effect(() => {
    // A new point can get the ID of a point that the core rejected or that a replay had.
    if (!selected) closeDetails();
  });

  $effect(() => {
    let map = mapState.map;
    void waypoints.current.generation;
    void retryCount;
    let active = true;
    available = [];
    loadError = mapState.waypointSourceStatus === 'failed';
    async function load() {
      let source = map?.getSource<GeoJSONSource>('waypoints');
      if (!source || !map?.isSourceLoaded('waypoints')) return;
      try {
        let data = (await source.getData()) as FeatureCollection<Point, WaypointProperties>;
        if (active) available = data.features;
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
    void covered;
    if (map) untrack(() => updateCamera(map));
  });
  $effect(() => {
    let map = mapState.map;
    void [routeKey, showsGlider];
    if (map && !moved) untrack(() => updateCamera(map));
  });

  /** Shows the complete task beside the sheet, except after the pilot moved the map. */
  function updateCamera(map: MapLibreMap) {
    if (!covered) return;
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
    // The list and the details of a point cover the same area, so the camera must not move.
    if (area.bottom === covered?.bottom && area.left === covered.left) return;
    // The full sheet in portrait leaves only a strip of the map.
    if (size !== 'full' || area.left > 0) covered = area;
  }

  function closeDetails() {
    selectedId = null;
  }

  /** Closes the details and the editor. */
  async function closeEditor() {
    closeDetails();
    // `closeControlSheet()` can go back in the history. Open details would stop this navigation.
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

{#if moved && covered && points.length > 0}
  <div class="show-all" style:--covered-bottom="{covered.bottom}px">
    <MapOverlayControl
      icon="i-mdi-fit-to-screen-outline"
      label={m.task_show_all()}
      onClick={() => (moved = false)}
    />
  </div>
{/if}

{#if selected}
  <PointSheet
    point={selected}
    {task}
    {taskEditor}
    isTaskTarget={navigation.current?.target.type === 'task'}
    {onSave}
    {saving}
    bind:size
    onCoveredArea={setCoveredArea}
    onBack={closeDetails}
    onClose={closeEditor}
  />
{:else}
  <TaskSheet
    {task}
    {taskEditor}
    distanceUnit={settings.current.units.distance}
    replaying={replay.current !== null}
    waypoints={available}
    waypointsFailed={loadError}
    onRetryWaypoints={retryLoad}
    {onSave}
    {saving}
    bind:size
    bind:scrollTop={listScrollTop}
    bind:expandedHeaderHeight={listHeaderHeight}
    onCoveredArea={setCoveredArea}
    onSelect={(id) => (selectedId = id)}
    onClose={closeControlSheet}
  >
    {#snippet actions()}
      <div class="actions">
        <!-- The core rejects the task as a target before it has two points. -->
        {#if task.points.length >= 2}
          <NavigateButton target={{ type: 'task' }} onNavigate={closeControlSheet} />
        {/if}
        <Button variant="destructive-outline" onclick={() => (confirmingStop = true)}>
          {m.task_stop()}
        </Button>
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
  .show-all {
    position: absolute;
    right: calc(1rem + var(--safe-area-right));
    bottom: calc(1rem + max(var(--covered-bottom), var(--safe-area-bottom)));
    pointer-events: auto;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
