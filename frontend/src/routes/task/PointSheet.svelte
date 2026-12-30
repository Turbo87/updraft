<!--
@component
The sheet with the details of a task point. Its buttons select, replace, remove, and move the
point, and open the page for its zone.

It replaces `TaskSheet` while it is open. The buttons that change the task ignore taps for 600 ms
after the sheet opens. The second tap of a double tap on a row of the list then has no effect.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import Button from '#lib/Button.svelte';
  import IconButton from '#lib/IconButton.svelte';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { pointRole, pointSymbol } from '#lib/task/points.js';
  import { zoneOf, zoneText } from '#lib/task/zones.js';
  import FailureNotice from './FailureNotice.svelte';
  import { freePointPlace, pointName } from './free-point';
  import HistoryButtons from './HistoryButtons.svelte';
  import NextMark from './NextMark.svelte';
  import PointBadge from './PointBadge.svelte';

  type Props = {
    /** A point of `taskEditor`. */
    point: TaskPoint;
    /** The task that the core published last. */
    task: PublishedTask;
    /** Has the points with the changes that the core has not published yet. */
    taskEditor: TaskEditor;
    /** The waypoints that tell where a free point is. */
    waypoints: WaypointFeature[];
    distanceUnit: DistanceUnit;
    /** Whether the task is the primary navigation target. */
    isTaskTarget: boolean;
    /** See `FailureNotice`. */
    onSave?: () => void;
    /** See `FailureNotice`. */
    saving?: boolean;
    size: SheetSize;
    /** Whether the sheet has the buttons for undo and redo. */
    showsHistory?: boolean;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    /** Opens the page for the zone. */
    onZone: () => void;
    /** Opens the search for another waypoint. */
    onReplace: () => void;
    /** Returns to the list of the points. */
    onBack: () => void;
    onClose: () => void;
  };

  let {
    point,
    task,
    taskEditor,
    waypoints,
    distanceUnit,
    isTaskTarget,
    onSave,
    saving,
    size = $bindable(),
    showsHistory = false,
    onCoveredArea,
    onZone,
    onReplace,
    onBack,
    onClose,
  }: Props = $props();

  /** The time for which the buttons ignore taps, in milliseconds. */
  const TAP_LOCK_MS = 600;
  const lockedUntil = performance.now() + TAP_LOCK_MS;

  const count = $derived(taskEditor.points.length);
  const index = $derived(taskEditor.points.findIndex(({ id }) => id === point.id));
  const place = $derived(freePointPlace(point, waypoints, distanceUnit));
  const isNext = $derived(point.id === task.target);

  function tap({ timeStamp }: MouseEvent, action: () => void) {
    if (timeStamp >= lockedUntil) action();
  }
</script>

<MapSheet label={m.task_point()} bind:size {onCoveredArea}>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader {compact} back={{ label: m.back(), onclick: onBack }} {onClose}>
      <PointBadge {index} {count} />
      <div class="identity">
        <span class="sr-only">{pointRole(index, count, taskEditor.rules.ruleSet)}</span>
        <h1>{pointName(point)}</h1>
        {#if place}<p>{place}</p>{/if}
        <p>
          {#if isNext}<NextMark /> ·{/if}
          {zoneText(zoneOf(point, index, count, task.zones))}
        </p>
      </div>
    </SheetHeader>
  {/snippet}

  {#snippet actions()}
    <div class="actions">
      <!-- The core rejects the task as a target before it has two points. -->
      <Button
        disabled={count < 2 || (isNext && isTaskTarget)}
        onclick={(event) => tap(event, () => taskEditor.select(point))}
      >
        <span class="i-mdi-navigation" aria-hidden="true"></span>
        {m.task_fly_here()}
      </Button>
      <Button variant="secondary" onclick={(event) => tap(event, onZone)}>
        <span class="i-mdi-target" aria-hidden="true"></span>
        {m.task_zone()}
      </Button>
      <Button variant="secondary" onclick={(event) => tap(event, onReplace)}>
        <span class="i-mdi-magnify" aria-hidden="true"></span>
        {m.task_replace()}
      </Button>
      <Button variant="secondary" onclick={(event) => tap(event, () => taskEditor.remove(point))}>
        <span class="i-mdi-delete-outline" aria-hidden="true"></span>
        {m.task_remove()}
      </Button>
    </div>
  {/snippet}

  <FailureNotice rejected={taskEditor.failed} {onSave} {saving} />
  {#if count > 1}
    <div class="order" role="group" aria-label={m.task_order()}>
      <span class="label">{m.task_order()}</span>
      <div class="buttons">
        <IconButton
          icon="i-mdi-arrow-up"
          label={m.task_earlier()}
          disabled={index === 0}
          onclick={(event) => tap(event, () => taskEditor.move(point, index - 1))}
        />
        <output>
          {index === 0
            ? m.task_order_first()
            : m.task_order_after({ symbol: pointSymbol(index - 1, count) })}
        </output>
        <IconButton
          icon="i-mdi-arrow-down"
          label={m.task_later()}
          disabled={index === count - 1}
          onclick={(event) => tap(event, () => taskEditor.move(point, index + 1))}
        />
      </div>
    </div>
  {/if}
  <!-- The header has no space for these buttons next to a long name. -->
  {#if showsHistory && taskEditor.hasSteps}
    <div class="history"><HistoryButtons {taskEditor} onTap={tap} /></div>
  {/if}
</MapSheet>

<style>
  .identity {
    flex: 1;
    min-width: 0;
    margin-inline-start: var(--space-2);
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font: var(--text-row-label);
    overflow-wrap: anywhere;
  }

  .identity p {
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  .actions {
    display: grid;
    /*
     * Two columns, also on a tablet. The buttons are below each other in the narrow panel of a small
     * phone in landscape.
     */
    grid-template-columns: repeat(auto-fit, minmax(max(8.5rem, 50% - var(--space-2)), 1fr));
    gap: var(--space-2);
  }

  .actions span {
    flex-shrink: 0;
    font-size: 1.5rem;
  }

  .order,
  .buttons {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .order {
    flex-wrap: wrap;
    padding: var(--space-3) var(--space-4);
  }

  .history {
    display: flex;
    justify-content: flex-end;
    padding-inline: var(--space-4);
  }

  .label {
    margin-inline-end: auto;
    font: var(--text-row-label);
  }

  output {
    min-width: 5rem;
    font: var(--text-row-value);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
</style>
