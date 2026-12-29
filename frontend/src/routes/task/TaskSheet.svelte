<!--
@component
The sheet of the task editor with the rules and the points of the task, and with buttons that add a
point, reverse the order, and open other tasks.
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
  import { distanceText } from '#lib/task/distance-range.js';
  import { taskLegs } from '#lib/task/legs.js';
  import { rulesText } from '#lib/task/rules.js';
  import { shapeText } from '#lib/task/shape.js';
  import AatNotice from './AatNotice.svelte';
  import FailureNotice from './FailureNotice.svelte';
  import HistoryButtons from './HistoryButtons.svelte';
  import PointList from './PointList.svelte';
  import WaypointFailure from './WaypointFailure.svelte';

  type Props = {
    /** The task that the core published last. */
    task: PublishedTask;
    /** Has the points and the rules with the changes that the core has not published yet. */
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
    /** Opens the list of all tasks. A replay and an empty task have no button for it. */
    onTasks: () => void;
    /** Opens the page for the rules. */
    onRules: () => void;
    /** Opens the details of the point with this ID. */
    onSelect: (id: number) => void;
    /** Opens a new empty task. A replay has no button for it. */
    onNew: () => void;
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
    onTasks,
    onRules,
    onSelect,
    onNew,
    onClose,
  }: Props = $props();

  let sheet = $state<MapSheet>();

  const title = $derived(replaying ? m.replay_task_heading() : m.task_heading());
  const points = $derived(taskEditor.points);
  const ruleSet = $derived(taskEditor.rules.ruleSet);
  const legs = $derived(taskLegs(points, task.zones));
  const historyInHeader = $derived(showsHistory && taskEditor.hasSteps);
  const shape = $derived(points.length < 2 ? undefined : shapeText(points, ruleSet));
  /**
   * The name that the pilot gave to the task. A replay shows none. Undo and redo leave no space for the name
   * and the shape together.
   */
  const name = $derived(replaying || (historyInHeader && shape) ? undefined : task.name);
  /**
   * The text of the header when no name shows. In a replay, the shape does not replace the title,
   * which tells that this is a copy.
   */
  const heading = $derived(replaying && shape ? `${title} · ${shape}` : (shape ?? title));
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
      {#if !replaying && points.length > 0}
        <button
          class={['tasks', { small: historyInHeader }]}
          type="button"
          aria-label={m.task_list()}
          onclick={onTasks}
        >
          <span class="i-mdi-folder-outline" aria-hidden="true"></span>
          <!-- A range such as "331–411 km" needs the space of the text next to undo and redo. -->
          {#if !historyInHeader}{m.task_list()}{/if}
        </button>
      {/if}
      <div class="heading">
        {#if legs.length > 0}
          <p class="total">{distanceText(points, ruleSet, task.zones, distanceUnit)}</p>
        {/if}
        <h1 class={{ named: name, 'below-total': legs.length > 0 }}>
          {#if name}
            <span class="name">{name}</span>
            {#if shape}<span class="shape">{` · ${shape}`}</span>{/if}
          {:else}
            {heading}
          {/if}
        </h1>
      </div>
      {#if historyInHeader}
        <HistoryButtons {taskEditor} variant="plain" />
      {/if}
    </SheetHeader>
  {/snippet}

  <FailureNotice rejected={taskEditor.failed} {onSave} {saving} />
  {#if onRetryWaypoints}<WaypointFailure onRetry={onRetryWaypoints} />{/if}
  {#if replaying}<div class="replay"><ReplayTaskNotice /></div>{/if}
  <button class="rules" type="button" onclick={onRules}>
    <span class="label">{m.task_rules()}</span>
    <span>{rulesText(taskEditor.rules)}</span>
    <span class="i-mdi-chevron-right chevron" aria-hidden="true"></span>
  </button>
  {#if points.length > 0 && ruleSet === 'aat'}<AatNotice />{/if}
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
      {#if !replaying}
        <Button variant="secondary" onclick={onNew}>
          <span class="i-mdi-plus" aria-hidden="true"></span>
          {m.task_new()}
        </Button>
      {/if}
    </div>
  {/if}
</MapSheet>

<style>
  /*
   * The height does not change when the total distance appears. The lowest sheet and the buttons on
   * the map thus stay in place while the pilot adds the second point. For the same reason, a long name
   * gets an ellipsis. Only the longer text of a replay can need a second line on a narrow screen.
   */
  .heading {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr);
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

  .named {
    display: flex;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .shape {
    flex: none;
    white-space: pre;
  }

  .below-total {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .tasks {
    display: grid;
    flex: 0 0 auto;
    place-items: center;
    min-width: var(--target-flight);
    height: var(--target-min);
    margin-inline-end: var(--space-2);
    padding: var(--space-1);
    border: 0;
    border-radius: var(--radius-control);
    background: var(--color-control-surface-raised);
    color: var(--color-text);
    font: 600 0.9375rem / 1 var(--font-ui);
    cursor: pointer;
  }

  .tasks.small {
    min-width: var(--target-min);
    margin-inline-end: 0;
  }

  .tasks:active {
    background: var(--color-control-surface-raised-pressed);
  }

  .tasks:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  .tasks span {
    font-size: 1.5rem;
  }

  .replay {
    padding: var(--space-3) var(--space-4) 0;
  }

  .rules {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-4);
    border: 0;
    border-bottom: 1px solid var(--color-separator);
    background: transparent;
    color: var(--color-text);
    font: var(--text-row-label);
    text-align: end;
    cursor: pointer;
  }

  .rules:active {
    background: var(--color-control-surface-pressed);
  }

  .rules:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .label {
    flex: 1;
    text-align: start;
  }

  .chevron {
    flex: 0 0 auto;
    color: var(--color-text-muted);
    font-size: 1.75rem;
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
