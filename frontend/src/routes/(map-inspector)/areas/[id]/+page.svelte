<!--
The details of an area of an AAT. The pilot moves the target of the area with a tap on the map. The core moves a place
beside the area to its edge.
-->
<script lang="ts">
  import type { Map as MapLibreMap, MapMouseEvent } from 'maplibre-gl';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';

  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { closestLongitude } from '#lib/geographic-position.js';
  import { canGoBackToList, goBackToList, returnToMap } from '#lib/map-inspector-history.js';
  import { HIT_RADIUS_PIXELS } from '#lib/map/hit-radius.js';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { TapLock } from '#lib/tap-lock.js';
  import { areaEdges, isInArea } from '#lib/task/areas.js';
  import { planValues } from '#lib/task/named-values.js';
  import NamedValues from '#lib/task/NamedValues.svelte';
  import { hasResult } from '#lib/task/progress.js';
  import { pointName } from '../../../task/free-point';
  import { getMapInspector } from '../../map-inspector';
  import AreaTargetBar from './AreaTargetBar.svelte';
  import { edgeDistance } from './edge-distance';

  /** The radius of the mark of the target, in CSS pixels. A tap on it would move the target by a random distance. */
  const MARK_RADIUS = 12;

  const { client, mapState, navigation, replay, settings } = getAppContext();
  const inspector = getMapInspector();
  const task = $derived(navigation.task);
  const values = $derived(navigation.taskValues);
  const units = $derived(settings.current.units);
  const index = $derived(inspector.areaIndex);
  const point = $derived(index === null ? undefined : task.points[index]);
  /** The index of the next point, or -1 after the finish. */
  const next = $derived(task.points.findIndex(({ id }) => id === task.target));
  /** Only the next area and the later ones have a target. */
  const hasTarget = $derived(index !== null && next >= 0 && index >= next);
  const manual = $derived(point !== undefined && values.manualTargets.includes(point.id));
  /** During a seek, the target is from another time of the flight. */
  const seeking = $derived(replay.current !== null && replay.current.seek !== null);

  let error = $state<string | null>(null);

  /** Locks also when another button takes the place of a tapped one. */
  const tapLock = new TapLock();
  $effect.pre(() => {
    void [page.params.id, hasTarget];
    tapLock.lock();
  });

  /** The shell does not keep the order of parallel commands, so each one waits for the one before it. */
  let lastChange = Promise.resolve();

  /** Moves the target of the open area, or makes it automatic with `null`. */
  function setTarget(position: LatLon | null) {
    if (!point) return;
    let { id } = point;
    let taskId = task.id;
    inspector.keepCamera();
    lastChange = lastChange.then(async () => {
      try {
        await client.changeTask(taskId, { type: 'setTarget', id, position });
        error = null;
      } catch {
        error = m.task_failed();
      }
    });
  }

  /** Whether the last touch of the map stopped a movement. The pilot then did not aim at a place. */
  let stoppedMap = false;

  /** Moves the target to a tapped place in the area or directly beside it. Other taps select a position. */
  function handleMapTap({ target: map, lngLat, point: tapped, originalEvent }: MapMouseEvent) {
    if (tapLock.ignores(originalEvent)) {
      inspector.continueFit();
      return true;
    }
    if (index === null || !hasTarget) return false;
    let { lat: latitudeDegrees, lng: longitudeDegrees } = lngLat.wrap();
    let position = { latitudeDegrees, longitudeDegrees };
    let project = ([longitude, latitude]: number[]) =>
      map.project([closestLongitude(longitude, lngLat.lng), latitude]);
    if (!isInArea(task, index, position)) {
      let edges = areaEdges(task, index).map((edge) => edge.map(project));
      if (edgeDistance(edges, tapped) > HIT_RADIUS_PIXELS) return false;
    }
    let target = values.route[index];
    let mark = target && project([target.longitudeDegrees, target.latitudeDegrees]);
    let isOnMark = mark && mark.dist(tapped) <= MARK_RADIUS;
    if (stoppedMap) inspector.continueFit();
    else if (!seeking && !isOnMark) setTarget(position);
    return true;
  }

  $effect(() => {
    mapState.tapHandler = handleMapTap;
    return () => (mapState.tapHandler = null);
  });

  /** Remembers whether the map moves at the begin of a touch, because MapLibre then stops it. */
  function watchTouches(map: MapLibreMap) {
    let container = map.getCanvasContainer();
    let touch = () => (stoppedMap = map.isMoving());
    container.addEventListener('pointerdown', touch, { capture: true });
    return () => container.removeEventListener('pointerdown', touch, { capture: true });
  }
  $effect(() => mapState.map && watchTouches(mapState.map));

  // A quick second tap moves the target again. It must not zoom the map.
  $effect(() => {
    let map = mapState.map;
    if (!map || !hasTarget) return;
    map.doubleClickZoom.disable();
    return () => map.doubleClickZoom.enable();
  });

  function openArea(index: number) {
    let id = String(task.points[index].id);
    error = null;
    let path = resolve('/(map-inspector)/areas/[id]', { id });
    // Without `reset`, the arrow keeps the focus.
    void goto(path, { replace: true, reset: false, state: page.state });
  }
</script>

{#snippet targetBar()}
  {#if index !== null}
    {let previous = $derived(index - 1)}
    {let following = $derived(index + 1)}
    <AreaTargetBar
      {manual}
      disabled={seeking || !values.route[index]}
      {tapLock}
      onManualChange={(manual) => setTarget(manual ? values.route[index] : null)}
      onPrevious={previous >= Math.max(next, 1) ? () => openArea(previous) : undefined}
      onNext={following < task.points.length - 1 ? () => openArea(following) : undefined}
    />
  {/if}
{/snippet}

<MapSheet
  label={index === null ? m.task_heading() : m.task_area({ number: index })}
  actions={hasTarget ? targetBar : undefined}
  onCoveredArea={inspector.setInset}
>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader
      {compact}
      back={canGoBackToList() ? { label: m.task_area_back(), onclick: goBackToList } : undefined}
      onClose={returnToMap}
    >
      <div class="identity">
        {#if point && index !== null}
          <h1>{pointName(point)}</h1>
          <p>{m.task_area({ number: index })}</p>
        {/if}
      </div>
    </SheetHeader>
  {/snippet}
  {#if index === null}
    <p class="status">{m.task_area_not_found()}</p>
  {:else}
    <div class="content">
      <!-- After the finish, no part of the task is left. -->
      {#if !hasResult(task)}
        <NamedValues values={planValues(task, values, units.distance, units.speed)} />
      {/if}
      {#if error}<p class="error" role="alert">{error}</p>{/if}
    </div>
  {/if}
</MapSheet>

<style>
  .identity {
    flex: 1;
    min-width: 0;
  }

  h1,
  p {
    margin: 0;
  }

  h1,
  .identity p {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  h1 {
    font: 700 1.375rem / 1.2 var(--font-ui);
  }

  .identity p {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .content {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-1) var(--space-4) var(--space-3);
  }

  .error {
    color: var(--color-error-text);
    font: var(--text-caption);
  }

  .status {
    padding: var(--space-3) var(--space-4) var(--space-6);
    color: var(--color-text-muted);
    font: var(--text-body);
  }
</style>
