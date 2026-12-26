<!--
@component
The sheet of the task editor with the points of the task, and with buttons that add a point, reverse
the order, and stop the task.
-->

<script lang="ts">
  import type { ComponentProps, Snippet } from 'svelte';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import Button from '#lib/Button.svelte';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ReplayTaskNotice from '#lib/replay/ReplayTaskNotice.svelte';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { taskLegs, totalDistance } from '#lib/task/legs.js';
  import { formatDistance } from '#lib/units.js';
  import FailureNotice from './FailureNotice.svelte';
  import HistoryButtons from './HistoryButtons.svelte';
  import PointList from './PointList.svelte';
  import WaypointFailure from './WaypointFailure.svelte';
  import ZoneNotice from './ZoneNotice.svelte';

  type Props = {
    /** The task that the core published last. */
    task: PublishedTask;
    /** Has the points with the changes that the core has not published yet. */
    taskEditor: TaskEditor;
    /** The waypoints that tell where a free point is. */
    waypoints: WaypointFeature[];
    distanceUnit: DistanceUnit;
    /** Whether the task belongs to a replay. */
    replaying: boolean;
    /** See `FailureNotice`. */
    onSave?: () => void;
    /** See `FailureNotice`. */
    saving?: boolean;
    /** Loads the waypoints again after a failure, or `undefined` without a failure. */
    onRetryWaypoints?: () => void;
    /** The action bar. For fewer than two points, it needs a button that adds a point. */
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
    /** Opens the search for a new point. */
    onAdd: () => void;
    /** Opens the details of the point with this ID. */
    onSelect: (id: number) => void;
    onStop: () => void;
    onClose: () => void;
  };

  let {
    task,
    taskEditor,
    waypoints,
    distanceUnit,
    replaying,
    onSave,
    saving,
    onRetryWaypoints,
    actions,
    size = $bindable(),
    showsHistory = false,
    scrollTop = $bindable(0),
    expandedHeaderHeight = $bindable(0),
    onCoveredArea,
    onAdd,
    onSelect,
    onStop,
    onClose,
  }: Props = $props();

  let sheet = $state<MapSheet>();

  const title = $derived(replaying ? m.replay_task_heading() : m.task_heading());
  const points = $derived(taskEditor.points);
  const legs = $derived(taskLegs(points));
  const total = $derived(totalDistance(legs));
</script>

<MapSheet
  bind:this={sheet}
  label={title}
  bind:size
  bind:scrollTop
  bind:expandedHeaderHeight
  {onCoveredArea}
  {actions}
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
  {#if onRetryWaypoints}<WaypointFailure onRetry={onRetryWaypoints} />{/if}
  {#if replaying}<div class="replay"><ReplayTaskNotice /></div>{/if}
  {#if points.length > 0}<ZoneNotice />{/if}
  <PointList
    {taskEditor}
    {legs}
    {task}
    {waypoints}
    {distanceUnit}
    {onSelect}
    reorder={{
      scroller: () => sheet?.scroller(),
      onDrop: () => sheet?.keepScrollPosition(),
    }}
  />
  {#if points.length > 0}
    <div class="buttons">
      {#if points.length >= 2}
        <Button variant="secondary" onclick={onAdd}>
          <span class="i-mdi-magnify" aria-hidden="true"></span>
          {m.task_add_by_name()}
        </Button>
        <Button variant="secondary" onclick={() => taskEditor.reverse()}>
          <span class="i-mdi-swap-vertical" aria-hidden="true"></span>
          {m.task_reverse()}
        </Button>
      {/if}
      <Button variant="destructive-outline" onclick={onStop}>{m.task_stop()}</Button>
    </div>
  {/if}
</MapSheet>

<style>
  /*
   * The height does not change when the total distance appears. The lowest sheet and the buttons on
   * the map thus stay in place while the pilot adds the second point.
   */
  .heading {
    display: grid;
    flex: 1;
    align-content: center;
    min-width: 0;
    min-height: 3.0625rem;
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

  .replay {
    padding: var(--space-3) var(--space-4) 0;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4) var(--space-4);
  }

  .buttons span {
    font-size: 1.5rem;
  }
</style>
