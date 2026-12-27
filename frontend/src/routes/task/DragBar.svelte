<!--
@component
The values of a dragged task point in a bar at the top of the map area that the sheet does not cover.
The bar is at the bottom only while the point is near the top, so that it never covers the point.
-->

<script lang="ts">
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { RuleSet } from '#lib/protocol/generated/RuleSet.js';
  import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { untrack } from 'svelte';

  import { m } from '#lib/paraglide/messages.js';
  import { distanceText } from '#lib/task/distance-range.js';
  import { formatLegLength, taskLegs, totalDistance } from '#lib/task/legs.js';
  import { pointSymbol } from '#lib/task/points.js';
  import { shapeText } from '#lib/task/shape.js';
  import { freePointPlace, pointName } from './free-point';
  import PointBadge from './PointBadge.svelte';

  type Props = {
    /** The points of the task with the dragged point at its new place. */
    points: TaskPoint[];
    /** The rule set of the task, which the shape and the distance need. */
    ruleSet: RuleSet;
    /** The zones of the rule set, which the distance range of an AAT needs. */
    zones: RuleSetZones;
    /** The ID of the dragged point. */
    id: number;
    /** The distance from the top of the screen to the dragged point, in CSS pixels. */
    y: number;
    /** Tells which neighbor is at the place of the point. It shows instead of the name. */
    problem: string | null;
    /** The waypoints that tell where a free point is. */
    waypoints: WaypointFeature[];
    /**
     * The screen area that the sheet covers, in CSS pixels from the bottom and the left edge of the
     * screen.
     */
    covered: { bottom: number; left: number };
    distanceUnit: DistanceUnit;
  };

  let { points, ruleSet, zones, id, y, problem, waypoints, covered, distanceUnit }: Props =
    $props();

  /** The space between the bar and the middle of the point, in CSS pixels. The point has a ring. */
  const GAP = 32;
  /** Keeps the bar at the bottom for a small move of the finger back, in CSS pixels. */
  const HYSTERESIS = 12;

  const index = $derived(points.findIndex((point) => point.id === id));
  const place = $derived(freePointPlace(points[index], waypoints, distanceUnit));
  const legs = $derived(taskLegs(points));
  const total = $derived(totalDistance(legs));
  const adjacentLegs = $derived([
    ...(index > 0 ? [{ text: m.task_leg_from, neighbor: index - 1, leg: legs[index - 1] }] : []),
    ...(index < legs.length
      ? [{ text: m.task_leg_to, neighbor: index + 1, leg: legs[index] }]
      : []),
  ]);

  let area = $state<HTMLElement>();
  let height = $state(0);
  let atBottom = $state(false);
  $effect.pre(() => {
    let limit = (area?.offsetTop ?? 0) + height + GAP;
    atBottom = y < limit + (untrack(() => atBottom) ? HYSTERESIS : 0);
  });
</script>

<div
  class={['area', { 'at-bottom': atBottom }]}
  style:--covered-bottom="{covered.bottom}px"
  style:--covered-left="{covered.left}px"
  bind:this={area}
>
  <div class="bar" bind:offsetHeight={height}>
    <div class="place">
      <PointBadge {index} count={points.length} />
      {#if problem}
        <span>{problem}</span>
      {:else}
        <strong>{pointName(points[index])}</strong>
        {#if place}<span class="free-place">{place}</span>{/if}
      {/if}
    </div>
    {#if legs.length > 0}
      <div class="legs">
        {#each adjacentLegs as { text, neighbor, leg } (neighbor)}
          <p>
            <span>{text({ symbol: pointSymbol(neighbor, points.length) })}</span>
            <b>{formatLegLength(leg, total, distanceUnit)}</b>
          </p>
        {/each}
      </div>
      <p class="total">
        <span>{shapeText(points, ruleSet)}</span>
        <b>{distanceText(points, ruleSet, zones, distanceUnit)}</b>
      </p>
    {/if}
  </div>
</div>

<style>
  .area {
    position: absolute;
    top: calc(var(--space-2) + var(--safe-area-top));
    right: calc(var(--space-2) + var(--safe-area-right));
    bottom: calc(var(--space-2) + max(var(--covered-bottom), var(--safe-area-bottom)));
    left: calc(var(--space-2) + max(var(--covered-left), var(--safe-area-left)));
    display: flex;
    align-items: flex-start;
    justify-content: center;
  }

  .at-bottom {
    align-items: flex-end;
  }

  .bar {
    width: min(100%, 28rem);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-card);
    background: var(--color-map-overlay-surface);
    box-shadow: var(--shadow-overlay);
    color: var(--color-map-overlay-text);
    font: var(--text-row-detail);
    font-variant-numeric: tabular-nums;
  }

  .place {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font: var(--text-row-label);
  }

  strong {
    min-width: 0;
    overflow: hidden;
    font-weight: inherit;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .free-place {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font: var(--text-row-detail);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .legs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    column-gap: var(--space-4);
    margin-top: var(--space-1);
  }

  p {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    margin: 0;
    white-space: nowrap;
  }

  b {
    font: 700 1.0625rem / 1.4 var(--font-numeric);
  }

  .total {
    margin-top: var(--space-1);
    padding-top: var(--space-1);
    border-top: 1px solid var(--color-separator);
  }
</style>
