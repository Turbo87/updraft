<!--
@component
The sheet of the task editor with the points of the task and the search for waypoints.

A focus of the search gives the sheet its full height and hides the action bar, because the on-screen
keyboard covers a large part of the screen.
-->

<script lang="ts">
  import type { ComponentProps, Snippet } from 'svelte';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
  import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { tick } from 'svelte';

  import Button from '#lib/Button.svelte';
  import MapSheet from '#lib/MapSheet.svelte';
  import { waypointTarget } from '#lib/navigation-target.js';
  import { navigationLabel } from '#lib/navigation.js';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import ReplayTaskNotice from '#lib/replay/ReplayTaskNotice.svelte';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import TextField from '#lib/TextField.svelte';
  import { formatDistance } from '#lib/units.js';
  import { formatLeg, taskLegs, totalDistance } from './legs';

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
    /** Saves the task again after a failed save, or `undefined` without a failed save. */
    onSave?: () => void;
    /** Whether `onSave` is still running. */
    saving?: boolean;
    /** The action bar for a task with points. */
    actions: Snippet;
    size: SheetSize;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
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
    saving = false,
    actions,
    size = $bindable(),
    onCoveredArea,
    onClose,
  }: Props = $props();

  const MAX_MATCHES = 30;

  let scrollTop = $state(0);
  let query = $state('');
  let searching = $state(false);
  let searchField = $state<HTMLElement>();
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

  function utcTime({ unixMilliseconds }: TaskTime) {
    return new Date(unixMilliseconds).toLocaleTimeString(getLocale(), { timeZone: 'UTC' });
  }
</script>

<svelte:window onresize={endSearchWithoutKeyboard} />

<MapSheet
  label={title}
  bind:size
  bind:scrollTop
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
    </SheetHeader>
  {/snippet}

  <div class="content">
    {#if taskEditor.failed || onSave}<p role="alert">{m.task_failed()}</p>{/if}
    {#if onSave}<Button onclick={onSave} loading={saving}>{m.retry()}</Button>{/if}
    {#if replaying}<ReplayTaskNotice />{/if}
    {#if task.progress.start}<p>{m.task_start()}: {utcTime(task.progress.start)} UTC</p>{/if}
    {#if task.progress.finish}<p>{m.task_finish()}: {utcTime(task.progress.finish)} UTC</p>{/if}
    <ol>
      {#each points as point, index (point.id)}
        <li aria-current={point.id === task.target ? 'step' : undefined}>
          {#if index > 0}
            <p class="leg">{formatLeg(legs[index - 1], total, distanceUnit)}</p>
          {/if}
          <span>
            {index === 0
              ? m.task_start()
              : index === points.length - 1
                ? m.task_finish()
                : m.task_turnpoint()} · 500 m
          </span>
          <div class="point">
            <Button
              class="name"
              variant="secondary"
              onclick={() => taskEditor.select(point)}
              disabled={points.length < 2}
            >
              {navigationLabel({ target: point.target })}
            </Button>
            <Button
              aria-label={m.task_up()}
              disabled={index === 0}
              onclick={() => taskEditor.move(point, index - 1)}
            >
              ↑
            </Button>
            <Button
              aria-label={m.task_down()}
              disabled={index === points.length - 1}
              onclick={() => taskEditor.move(point, index + 1)}
            >
              ↓
            </Button>
            <Button aria-label={m.task_remove()} onclick={() => taskEditor.remove(point)}>×</Button>
          </div>
        </li>
      {/each}
    </ol>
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
  </div>
</MapSheet>

<style>
  .heading {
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

  .leg {
    font: var(--text-row-value);
    font-variant-numeric: tabular-nums;
  }

  h2 {
    margin: 0;
    padding-block: var(--space-4) var(--space-2);
    font: var(--text-row-label);
  }

  .content {
    padding: var(--space-3) var(--space-4) var(--space-4);
  }

  p {
    margin: 0 0 var(--space-3);
  }

  ol {
    display: grid;
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li[aria-current] {
    border-left: 3px solid currentColor;
    padding-left: var(--space-2);
  }

  .point {
    display: flex;
    gap: var(--space-2);
  }

  .point :global(.name) {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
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
