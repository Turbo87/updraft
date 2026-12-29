<!--
@component
The sheet with the preview of a new point. The header tells where the point is, how much longer it makes
the task, and the new total distance. For an AAT, it shows the new distance range instead of the last two.
The buttons insert the point, or show it in another leg.

It replaces `TaskSheet` while the preview shows. The list has the new point, but its order is fixed.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
  import type { WaypointFeature } from '#lib/waypoints.js';
  import type { PreviewedPoint } from './insertion-preview.svelte';

  import Button from '#lib/Button.svelte';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { distanceText } from '#lib/task/distance-range.js';
  import { taskLegs } from '#lib/task/legs.js';
  import { pointSymbol } from '#lib/task/points.js';
  import { formatDistance } from '#lib/units.js';
  import { freePointPlace, pointName } from './free-point';
  import PointBadge from './PointBadge.svelte';
  import PointList from './PointList.svelte';

  type Props = {
    point: PreviewedPoint;
    /** The task that the core published last. */
    task: PublishedTask;
    /** Has the points with the new one. */
    taskEditor: TaskEditor;
    /** The waypoints that tell where a free point is. */
    waypoints: WaypointFeature[];
    distanceUnit: DistanceUnit;
    size: SheetSize;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    onOtherLeg: () => void;
    onInsert: () => void;
    onCancel: () => void;
    /** Receives the ID of a point of the list that the pilot tapped. It can be the new point. */
    onSelect: (id: number) => void;
  };

  let {
    point,
    task,
    taskEditor,
    waypoints,
    distanceUnit,
    size = $bindable(),
    onCoveredArea,
    onOtherLeg,
    onInsert,
    onCancel,
    onSelect,
  }: Props = $props();

  const points = $derived(taskEditor.points);
  const legs = $derived(taskLegs(points, task.zones));
  const place = $derived(freePointPlace(points[point.index], waypoints, distanceUnit));
  const leg = $derived.by(() => {
    let [previous, next] = [point.index - 1, point.index + 1].map((index) =>
      pointSymbol(index, points.length),
    );
    return m.task_between({ previous, next });
  });

  const ruleSet = $derived(taskEditor.rules.ruleSet);
  const distance = $derived(distanceText(points, ruleSet, task.zones, distanceUnit));
</script>

<MapSheet label={m.task_new_point()} bind:size {onCoveredArea}>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader {compact} closeLabel={m.cancel()} onClose={onCancel}>
      <PointBadge index={point.index} count={points.length} marked />
      <div class="identity">
        <h1>{pointName(points[point.index])}</h1>
        {#if place}<p class="free-place">{place}</p>{/if}
        {#if ruleSet === 'aat'}
          <p>{leg} · <b>{distance}</b></p>
        {:else}
          {let detour = $derived(formatDistance(point.detourMeters, distanceUnit))}
          <p>{leg} · <b>+{detour}&nbsp;{distanceUnit}</b> · {distance}</p>
        {/if}
      </div>
    </SheetHeader>
  {/snippet}

  {#snippet actions()}
    <div class="actions">
      <Button variant="secondary" disabled={!point.hasOtherLeg} onclick={onOtherLeg}>
        <span class="i-mdi-swap-horizontal" aria-hidden="true"></span>
        {m.task_other_leg()}
      </Button>
      <Button onclick={onInsert}>
        <span class="i-mdi-check" aria-hidden="true"></span>
        {m.task_insert()}
      </Button>
    </div>
  {/snippet}

  <PointList {taskEditor} {legs} {task} {waypoints} {distanceUnit} {onSelect} markedId={point.id} />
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

  /* A longer name does not change the height of the sheet, so that the buttons stay in place. */
  h1,
  .free-place {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  h1 {
    font: var(--text-row-label);
  }

  p {
    color: var(--color-text-muted);
    font: var(--text-caption);
    font-variant-numeric: tabular-nums;
  }

  .actions {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-2);
  }

  .actions span {
    flex-shrink: 0;
    font-size: 1.5rem;
  }
</style>
