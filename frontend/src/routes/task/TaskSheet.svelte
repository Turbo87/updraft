<!--
@component
The sheet of the task editor with the points of the task, a button that reverses their order, and the
search for waypoints.

A focus of the search gives the sheet its full height and hides the action bar, because the on-screen
keyboard covers a large part of the screen.
-->

<script lang="ts">
  import type { ComponentProps, Snippet } from 'svelte';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { tick } from 'svelte';

  import Button from '#lib/Button.svelte';
  import MapSheet from '#lib/MapSheet.svelte';
  import { waypointTarget } from '#lib/navigation-target.js';
  import { m } from '#lib/paraglide/messages.js';
  import ReplayTaskNotice from '#lib/replay/ReplayTaskNotice.svelte';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import TextField from '#lib/TextField.svelte';
  import { formatDistance } from '#lib/units.js';
  import FailureNotice from './FailureNotice.svelte';
  import HistoryButtons from './HistoryButtons.svelte';
  import { taskLegs, totalDistance } from './legs';
  import PointList from './PointList.svelte';

  type Props = {
    /** The task that the core published last. */
    task: PublishedTask;
    /** Has the points with the changes that the core has not published yet. */
    taskEditor: TaskEditor;
    distanceUnit: DistanceUnit;
    /** Whether the task belongs to a replay. */
    replaying: boolean;
    /** All waypoints that the search can find. */
    waypoints: WaypointFeature[];
    waypointsFailed: boolean;
    onRetryWaypoints: () => void;
    /** See `FailureNotice`. */
    onSave?: () => void;
    /** See `FailureNotice`. */
    saving?: boolean;
    /** The action bar for a task with points. */
    actions: Snippet;
    size: SheetSize;
    /** Whether the sheet has the buttons for undo and redo. */
    showsHistory?: boolean;
    /** The scroll position of the list. See `MapSheet`. */
    scrollTop?: number;
    /** See `MapSheet`. */
    expandedHeaderHeight?: number;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    /** Opens the details of the point with this ID. */
    onSelect: (id: number) => void;
    onClose: () => void;
  };

  let {
    task,
    taskEditor,
    distanceUnit,
    replaying,
    waypoints,
    waypointsFailed,
    onRetryWaypoints,
    onSave,
    saving,
    actions,
    size = $bindable(),
    showsHistory = false,
    scrollTop = $bindable(0),
    expandedHeaderHeight = $bindable(0),
    onCoveredArea,
    onSelect,
    onClose,
  }: Props = $props();

  const MAX_MATCHES = 30;

  let query = $state('');
  let searching = $state(false);
  let searchField = $state<HTMLElement>();
  let sheet = $state<MapSheet>();
  /** The height of the page before the on-screen keyboard made it lower, in CSS pixels. */
  let heightWithoutKeyboard = 0;

  const title = $derived(replaying ? m.replay_task_heading() : m.task_heading());
  const points = $derived(taskEditor.points);
  const legs = $derived(taskLegs(points));
  const total = $derived(totalDistance(legs));
  const matches = $derived.by(() => {
    let text = query.toLocaleLowerCase();
    return waypoints
      .filter(({ properties }) => properties.name.toLocaleLowerCase().includes(text))
      .slice(0, MAX_MATCHES);
  });

  async function startSearch() {
    searching = true;
    heightWithoutKeyboard = window.innerHeight;
    size = 'full';
    // The sheet uses this value only when a new size lets the list scroll.
    scrollTop = searchField?.offsetTop ?? 0;
    await tick();
    searchField?.scrollIntoView();
  }

  /** Takes the focus from the search field, which ends the search. */
  function endSearch() {
    if (searching && document.activeElement instanceof HTMLElement) document.activeElement.blur();
  }

  // Android closes the on-screen keyboard with Back, but the field keeps the focus.
  function endSearchWithoutKeyboard() {
    if (window.innerHeight >= heightWithoutKeyboard) endSearch();
  }

  function add(waypoint: WaypointFeature) {
    taskEditor.add(waypointTarget(waypoint));
    endSearch();
  }
</script>

<svelte:window onresize={endSearchWithoutKeyboard} />

<MapSheet
  bind:this={sheet}
  label={title}
  bind:size
  bind:scrollTop
  bind:expandedHeaderHeight
  {onCoveredArea}
  actions={points.length && !searching ? actions : undefined}
>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader {compact} {onClose}>
      <div class="heading">
        {#if legs.length > 0}
          <p class="total">{formatDistance(total, distanceUnit)} {distanceUnit}</p>
        {/if}
        <h1 class={{ 'below-total': legs.length > 0 }}>{title}</h1>
      </div>
      {#if showsHistory && taskEditor.hasSteps}
        <HistoryButtons {taskEditor} variant="plain" />
      {/if}
    </SheetHeader>
  {/snippet}

  <FailureNotice rejected={taskEditor.failed} {onSave} {saving} />
  {#if replaying}<div class="replay"><ReplayTaskNotice /></div>{/if}
  <PointList
    {taskEditor}
    {legs}
    {task}
    {distanceUnit}
    {onSelect}
    scroller={() => sheet?.scroller()}
    onDrop={() => sheet?.keepScrollPosition()}
  />
  {#if points.length >= 2}
    <div class="order">
      <!-- The end of the search moves the button, so it must not happen before the click. -->
      <Button
        variant="secondary"
        onmousedown={(event) => event.preventDefault()}
        onclick={() => taskEditor.reverse()}
      >
        <span class="i-mdi-swap-vertical" aria-hidden="true"></span>
        {m.task_reverse()}
      </Button>
    </div>
  {/if}
  <section class={{ searching }}>
    <h2>{m.task_add()}</h2>
    <div bind:this={searchField}>
      <TextField
        label={m.task_search()}
        type="search"
        autocomplete="off"
        enterkeyhint="search"
        spellcheck={false}
        bind:value={query}
        onfocus={startSearch}
        onblur={() => (searching = false)}
      />
    </div>
    {#if waypointsFailed}
      <p role="alert">{m.waypoint_load_failed()}</p>
      <Button onclick={onRetryWaypoints}>{m.retry()}</Button>
    {/if}
    <div class="matches">
      {#each matches as waypoint (waypoint.properties.id)}
        <!-- The end of the search moves the buttons, so it must not happen before the click. -->
        <Button
          variant="secondary"
          onmousedown={(event) => event.preventDefault()}
          onclick={() => add(waypoint)}
        >
          {waypoint.properties.name}
        </Button>
      {/each}
    </div>
  </section>
</MapSheet>

<style>
  .heading {
    flex: 1;
    min-width: 0;
  }

  h1 {
    margin: 0;
    font: var(--text-screen-title);
  }

  .total {
    margin: 0;
    font: var(--text-value-sm);
    font-variant-numeric: tabular-nums;
  }

  .below-total {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  h2 {
    margin: 0;
    padding-block: var(--space-4) var(--space-2);
    font: var(--text-row-label);
  }

  .replay {
    padding: var(--space-3) var(--space-4) 0;
  }

  .order {
    padding: var(--space-2) var(--space-4) 0;
  }

  .order span {
    font-size: 1.5rem;
  }

  p {
    margin: 0 0 var(--space-3);
  }

  section {
    padding: 0 var(--space-4) var(--space-4);
  }

  /* With a few matches, the search field must also be able to scroll to the top of the list. */
  .searching {
    min-height: 100vh;
  }

  .matches {
    display: grid;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }
</style>
