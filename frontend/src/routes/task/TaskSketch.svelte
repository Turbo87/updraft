<!--
@component
A small drawing of the route of a task with north at the top. A larger dot marks the start.
-->

<script lang="ts">
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

  import { routeCoordinates } from '#lib/map/task-route.js';

  type Props = {
    /** At least one point. */
    points: TaskPoint[];
  };

  let { points }: Props = $props();

  const SIZE = 48;
  /** The space for the dots at each edge. */
  const EDGE = 6;

  const places = $derived.by(() => {
    let route = routeCoordinates(points);
    let scale = Math.cos((route[0][1] * Math.PI) / 180);
    let xs = route.map(([longitude]) => longitude * scale);
    let ys = route.map(([, latitude]) => -latitude);
    let [left, right] = [Math.min(...xs), Math.max(...xs)];
    let [top, bottom] = [Math.min(...ys), Math.max(...ys)];
    // Points at only one place have no size.
    let zoom = (SIZE - 2 * EDGE) / (Math.max(right - left, bottom - top) || 1);
    return route.map((_, index) => ({
      x: SIZE / 2 + (xs[index] - (left + right) / 2) * zoom,
      y: SIZE / 2 + (ys[index] - (top + bottom) / 2) * zoom,
    }));
  });
</script>

<svg viewBox="0 0 {SIZE} {SIZE}" width={SIZE} height={SIZE} aria-hidden="true">
  <polyline points={places.map(({ x, y }) => `${x},${y}`).join(' ')} />
  {#each places as { x, y }, index (index)}
    <circle cx={x} cy={y} r={index === 0 ? 4 : 2.5} />
  {/each}
</svg>

<style>
  svg {
    flex: 0 0 auto;
  }

  polyline {
    fill: none;
    stroke: currentcolor;
    stroke-width: 2;
    stroke-linejoin: round;
  }

  circle {
    fill: currentcolor;
  }
</style>
