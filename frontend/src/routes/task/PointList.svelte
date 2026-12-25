<!--
@component
The points of the task with the legs between them. A tap on a point opens its details.
-->

<script lang="ts">
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
  import type { Leg } from './legs';

  import { navigationLabel } from '#lib/navigation.js';
  import { m } from '#lib/paraglide/messages.js';
  import { formatLeg, totalDistance } from './legs';
  import NextMark from './NextMark.svelte';
  import PointBadge from './PointBadge.svelte';
  import { pointRole } from './points';

  type Props = {
    points: TaskPoint[];
    /** The legs between `points`. */
    legs: Leg[];
    /** The task that the core published last. It has the next point and the times. */
    task: PublishedTask;
    distanceUnit: DistanceUnit;
    /** Receives the ID of the point that the pilot tapped. */
    onSelect: (id: number) => void;
  };

  let { points, legs, task, distanceUnit, onSelect }: Props = $props();

  const total = $derived(totalDistance(legs));

  /** Returns the time when Updraft detected the start or the finish, such as `12:39:32 UTC`. */
  function detectionTime(index: number): string | null {
    let { start, finish } = task.progress;
    let time = index === 0 ? start : index === points.length - 1 ? finish : null;
    return time && `${new Date(time.unixMilliseconds).toISOString().slice(11, 19)} UTC`;
  }
</script>

<ol>
  {#each points as point, index (point.id)}
    {let time = $derived(detectionTime(index))}
    <li>
      {#if index > 0}
        <p class="leg">{formatLeg(legs[index - 1], total, distanceUnit)}</p>
      {/if}
      <!-- The end of the search moves the rows, so it must not happen before the click. -->
      <button
        type="button"
        onmousedown={(event) => event.preventDefault()}
        onclick={() => onSelect(point.id)}
      >
        <PointBadge {index} count={points.length} />
        <span class="text">
          <span class="sr-only">{pointRole(index, points.length)}</span>
          <span class="name">{navigationLabel({ target: point.target })}</span>
          <span class="detail">
            {#if point.id === task.target}<NextMark /> ·{/if}
            {m.task_cylinder({ radius: '500\u00a0m' })}
            {#if time}· <span class="time">{time}</span>{/if}
          </span>
        </span>
      </button>
    </li>
  {/each}
</ol>

<style>
  ol {
    margin: 0;
    padding: var(--space-1) 0;
    list-style: none;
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

  /* The lines of the legs and the rows join the circles of all points. */
  .leg::before,
  button::before {
    content: '';
    position: absolute;
    top: 0;
    bottom: 0;
    left: calc(var(--space-4) + 1rem - 1.5px);
    width: 3px;
    background: var(--color-indigo-600);
  }

  li:first-child button::before {
    top: 50%;
  }

  li:last-child button::before {
    bottom: 50%;
  }

  button {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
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
