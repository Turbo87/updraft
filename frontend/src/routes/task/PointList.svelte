<!--
@component
The points of the task with the legs between them. The page handles a tap on a point, and a drag of its
handle changes the order.
-->

<script lang="ts">
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
  import type { Leg } from '#lib/task/legs.js';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { formatLeg, totalDistance } from '#lib/task/legs.js';
  import { pointRole } from '#lib/task/points.js';
  import { zoneOf, zoneText } from '#lib/task/zones.js';
  import { freePointPlace, pointName } from './free-point';
  import NextMark from './NextMark.svelte';
  import { PointDrag } from './point-drag.svelte';
  import PointBadge from './PointBadge.svelte';

  type Props = {
    /** Has the points with the changes that the core has not published yet. */
    taskEditor: TaskEditor;
    /** The legs between the points of `taskEditor`. */
    legs: Leg[];
    /** The task that the core published last. It has the next point, the times, and the zones. */
    task: PublishedTask;
    /** The waypoints that tell where a free point is. */
    waypoints: WaypointFeature[];
    distanceUnit: DistanceUnit;
    /** Receives the ID of the point that the pilot tapped. */
    onSelect: (id: number) => void;
    /** The ID of a point whose circle has a ring. */
    markedId?: number;
    /** Lets the pilot change the order. Without it, the rows have no handle. */
    reorder?: {
      /** Returns the element that scrolls the list. */
      scroller: () => HTMLElement | undefined;
      /** Runs after each drag that was not canceled. The drag can have scrolled the list. */
      onDrop: () => void;
    };
  };

  let { taskEditor, legs, task, waypoints, distanceUnit, onSelect, markedId, reorder }: Props =
    $props();

  let list = $state<HTMLElement>();
  const drag = new PointDrag({
    taskEditor: () => taskEditor,
    list: () => list,
    scroller: () => reorder?.scroller(),
    onDrop: () => reorder?.onDrop(),
  });
  $effect(() => () => drag.destroy());

  const points = $derived(taskEditor.points);
  const total = $derived(totalDistance(legs));

  /**
   * Returns the time when Updraft detected the start or the finish, such as `12:39:32 UTC`. A point
   * that became the start or the finish with the last edit has no time yet.
   */
  function detectionTime(index: number): string | null {
    let { reached } = task.progress;
    let time =
      index === 0 && points[index].id === task.points[0]?.id
        ? reached[0]
        : index === points.length - 1 && points[index].id === task.points.at(-1)?.id
          ? reached.at(-1)
          : null;
    return time ? `${new Date(time.unixMilliseconds).toISOString().slice(11, 19)} UTC` : null;
  }
</script>

<ol bind:this={list}>
  {#each points as point, index (point.id)}
    {let time = $derived(detectionTime(index))}
    {let dragged = $derived(point.id === drag.id)}
    {let place = $derived(freePointPlace(point, waypoints, distanceUnit))}
    <li>
      {#if index > 0}
        <p class="leg">{formatLeg(legs[index - 1], total, distanceUnit)}</p>
      {/if}
      <div class="slot">
        <div
          class={['row', { dragged }]}
          style:transform={dragged ? `translateY(${drag.offset}px)` : null}
        >
          <button type="button" onclick={() => onSelect(point.id)}>
            <PointBadge {index} count={points.length} marked={point.id === markedId} />
            <span class="text">
              <span class="sr-only">{pointRole(index, points.length)}</span>
              <span class="name">{pointName(point)}</span>
              {#if place}<span class="detail">{place}</span>{/if}
              <span class="detail">
                {#if point.id === task.target}<NextMark /> ·{/if}
                {zoneText(zoneOf(point, index, points.length, task.zones))}
                {#if time}· <span class="time">{time}</span>{/if}
              </span>
            </span>
          </button>
          {#if reorder && points.length >= 2}
            <!--
              The details have buttons that change the order without a drag. Svelte handles
              `onpointerdown` at the root, which is too late to keep the event from the sheet.
            -->
            <span
              class="handle"
              aria-hidden="true"
              onpointerdowncapture={(event) => drag.start(event, index)}
            >
              <span class="i-mdi-drag-horizontal-variant"></span>
            </span>
          {/if}
        </div>
      </div>
    </li>
  {/each}
</ol>

<style>
  ol {
    position: relative;
    margin: 0;
    padding: var(--space-1) 0;
    list-style: none;
    /* A new order must not scroll the list. The browser would follow a row that changes its place. */
    overflow-anchor: none;
  }

  .leg {
    position: relative;
    margin: 0;
    /* The text starts below the names. */
    padding-inline: calc(var(--space-4) + 2rem + var(--space-3)) var(--space-4);
    color: var(--color-text-muted);
    font: 600 1rem / 1.5rem var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  /*
   * The lines join the circles of all points. The line of the slot fills the gap below a dragged row,
   * and the line of the button covers the background of a pressed button.
   */
  .leg::before,
  .slot::before,
  button::before {
    content: '';
    position: absolute;
    top: 0;
    bottom: 0;
    left: calc(var(--space-4) + 1rem - 1.5px);
    width: 3px;
    background: var(--color-indigo-600);
  }

  li:first-child .slot::before,
  li:first-child button::before {
    top: 50%;
  }

  li:last-child .slot::before,
  li:last-child button::before {
    bottom: 50%;
  }

  /* The place of a row. The row of a dragged point leaves it. */
  .slot {
    position: relative;
  }

  .row {
    position: relative;
    display: flex;
  }

  .dragged {
    z-index: 1;
    background: var(--color-card-surface);
    box-shadow: var(--shadow-overlay);
  }

  .dragged button::before {
    content: none;
  }

  button {
    position: relative;
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
    min-height: var(--target-flight);
    padding: var(--space-1) var(--space-4);
    border: 0;
    background: transparent;
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
  }

  button:active {
    background: var(--color-control-surface-pressed);
  }

  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .handle {
    display: grid;
    flex: 0 0 auto;
    place-items: center;
    width: var(--target-flight);
    color: var(--color-text-muted);
    font-size: 1.75rem;
    cursor: grab;
    touch-action: none;
  }

  .dragged .handle {
    cursor: grabbing;
  }

  .text {
    display: grid;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .name {
    font: var(--text-row-label);
  }

  .detail {
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  .time {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
</style>
