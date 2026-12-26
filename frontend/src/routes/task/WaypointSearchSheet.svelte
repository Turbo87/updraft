<!--
@component
The page of the task editor that finds a waypoint by its name. The nearest waypoints show first, also
without a text.

It replaces `TaskSheet` or `PointSheet` while it is open. The search field gets the focus at once, so
that the on-screen keyboard opens with the page.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';
  import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import { positionCoordinates } from '#lib/map/ownship.js';
  import { routeCoordinates } from '#lib/map/task-route.js';
  import MapSheet from '#lib/MapSheet.svelte';
  import { areAtSamePlace, waypointTarget } from '#lib/navigation-target.js';
  import { navigationLabel } from '#lib/navigation.js';
  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { pointRole } from '#lib/task/points.js';
  import TextField from '#lib/TextField.svelte';
  import { formatBearing, formatDistance } from '#lib/units.js';
  import WaypointSymbol from '#lib/WaypointSymbol.svelte';
  import { findWaypoints, sortedWaypoints } from './waypoint-search';

  type Props = {
    /** Has the points with the changes that the core has not published yet. */
    taskEditor: TaskEditor;
    /**
     * The point of `taskEditor` that gets the selected waypoint. Without it, the waypoint becomes a
     * new point. See `TaskEditor.add()` for its place.
     */
    replaced?: TaskPoint;
    /** All waypoints that the search can find. */
    waypoints: WaypointFeature[] | 'loading' | 'failed';
    /** Loads the waypoints again after a failure. */
    onRetry: () => void;
    /** The position of the glider. In a task without points, the distances start here. */
    glider: LatLon | null;
    distanceUnit: DistanceUnit;
    size: SheetSize;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    /** Receives the selected waypoint. */
    onPick: (target: NavigationTarget) => void;
    /** Returns to the sheet from before the search. */
    onBack: () => void;
    onClose: () => void;
  };

  let {
    taskEditor,
    replaced,
    waypoints,
    onRetry,
    glider,
    distanceUnit,
    size = $bindable(),
    onCoveredArea,
    onPick,
    onBack,
    onClose,
  }: Props = $props();

  const MAX_RESULTS = 50;

  let query = $state('');
  let sheet = $state<MapSheet>();
  /** The position when the page opened. A later one would move the rows below the finger. */
  const start = untrack(() => glider && positionCoordinates(glider));

  const points = $derived(taskEditor.points);
  /** The point from which the distances start. */
  const from = $derived(replaced ?? points[taskEditor.newPointIndex - 1]);
  const origin = $derived(from ? routeCoordinates([from])[0] : start);
  const sorted = $derived(typeof waypoints === 'string' ? [] : sortedWaypoints(waypoints, origin));
  const results = $derived(findWaypoints(sorted, query, MAX_RESULTS));

  /**
   * The points at whose places the search does not accept a waypoint, with a text for their rows. Two
   * points that follow each other must not be at the same place.
   */
  const blocked = $derived.by(() => {
    let place = replaced
      ? points.findIndex(({ id }) => id === replaced.id)
      : taskEditor.newPointIndex;
    // A new point moves the point at its index to the next one.
    let next = replaced ? place + 1 : place;
    let role = (index: number) =>
      replaced || taskEditor.closed ? pointRole(index, points.length) : m.task_last_point();
    return points
      .map((point, index) => ({ point, text: role(index) }))
      .slice(Math.max(0, place - 1), next + 1);
  });

  const title = $derived(
    replaced
      ? m.task_replace_point({ name: navigationLabel({ target: replaced.target }) })
      : m.task_add_by_name(),
  );
  const distanceNote = $derived.by(() => {
    if (replaced) return m.task_search_from_point();
    if (from) return m.task_search_from({ name: navigationLabel({ target: from.target }) });
    return start && m.task_search_from_glider();
  });
  /** Tells why the list has no rows. The error of a failure is not a part of this text. */
  const emptyNote = $derived.by(() => {
    if (results.length > 0 || waypoints === 'failed') return '';
    if (waypoints === 'loading') return m.waypoint_loading();
    return waypoints.length > 0 ? m.task_search_no_match() : m.task_search_no_waypoints();
  });

  function showFirstResult() {
    sheet?.scroller()?.scrollTo({ top: 0 });
  }
</script>

<MapSheet bind:this={sheet} label={title} bind:size {onCoveredArea}>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader {compact} back={{ label: m.back(), onclick: onBack }} {onClose}>
      <div class="field">
        <TextField
          label={m.task_search()}
          labelHidden
          type="search"
          autocomplete="off"
          enterkeyhint="search"
          spellcheck={false}
          placeholder={m.task_search()}
          bind:value={query}
          oninput={showFirstResult}
          onkeydown={({ key, currentTarget }) => key === 'Enter' && currentTarget.blur()}
          {@attach (input) => input.focus({ preventScroll: true })}
        />
      </div>
    </SheetHeader>
  {/snippet}

  <div class="heading">
    <h1>{title}</h1>
    {#if distanceNote}<p>{distanceNote}</p>{/if}
  </div>
  {#if waypoints === 'failed'}
    <div class="failure">
      <p role="alert">{m.waypoint_load_failed()}</p>
      <Button onclick={onRetry}>{m.retry()}</Button>
    </div>
  {/if}
  <!-- Screen readers announce a text reliably only when its region exists before it. -->
  <p class="note" role="status">{emptyNote}</p>
  <ul>
    {#each results as { waypoint, leg } (waypoint.properties.id)}
      {let { name, kind, runwayDirection } = $derived(waypoint.properties)}
      {let target = $derived(waypointTarget(waypoint))}
      {let block = $derived(blocked.find(({ point }) => areAtSamePlace(point.target, target)))}
      <li>
        <button type="button" disabled={block !== undefined} onclick={() => onPick(target)}>
          <WaypointSymbol {kind} {runwayDirection} />
          <span class="name">{name}</span>
          {#if block}
            <span class="detail">{block.text}</span>
          {:else if leg}
            <span class="detail">
              {formatDistance(leg.distanceMeters, distanceUnit)}&nbsp;{distanceUnit} · {formatBearing(
                leg.bearingDegrees,
              )}
            </span>
          {/if}
        </button>
      </li>
    {/each}
  </ul>
</MapSheet>

<style>
  .field {
    flex: 1;
    min-width: 0;
  }

  .heading {
    padding: var(--space-2) var(--space-4);
  }

  /* In landscape, the on-screen keyboard leaves space for the field and one result. */
  @media (max-height: 16rem) {
    .heading {
      display: none;
    }
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font: var(--text-row-label);
    overflow-wrap: anywhere;
  }

  .heading p {
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  .failure,
  .note:not(:empty) {
    display: grid;
    gap: var(--space-3);
    justify-items: start;
    padding: var(--space-3) var(--space-4);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    --waypoint-symbol-size: 1.5rem;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: var(--target-flight);
    padding: var(--space-1) var(--space-4);
    border: 0;
    border-top: 1px solid var(--color-separator);
    background: transparent;
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
  }

  button:active:not(:disabled) {
    background: var(--color-control-surface-pressed);
  }

  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  button:disabled {
    color: var(--color-disabled-text);
    cursor: not-allowed;
  }

  .name {
    flex: 1;
    min-width: 0;
    font: var(--text-row-label);
    overflow-wrap: anywhere;
  }

  .detail {
    color: var(--color-text-muted);
    font: 600 1rem / 1.5rem var(--font-numeric);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  button:disabled .detail {
    color: inherit;
  }

  button:disabled :global(.waypoint-symbol) {
    opacity: 0.45;
  }
</style>
