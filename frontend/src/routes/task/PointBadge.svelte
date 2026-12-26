<!--
@component
The circle with the symbol of a task point. It is hidden from assistive technology, so show the role
of the point as text too.
-->

<script lang="ts">
  import { pointSymbol } from '#lib/task/points.js';

  type Props = {
    /** The index of the point in the task. */
    index: number;
    /** The number of points in the task. */
    count: number;
    /** Whether the circle has the ring that a marked point has on the map. */
    marked?: boolean;
  };

  let { index, count, marked = false }: Props = $props();
</script>

<span class={{ marked }} aria-hidden="true">{pointSymbol(index, count)}</span>

<style>
  span {
    /* Keeps the circle above the line of the legs. */
    position: relative;
    display: grid;
    flex: 0 0 auto;
    place-items: center;
    width: 2rem;
    height: 2rem;
    border-radius: 50%;
    background: var(--color-indigo-600);
    color: white;
    font: 700 1.0625rem / 1 var(--font-numeric);
  }

  .marked {
    box-shadow: 0 0 0 4px var(--color-amber-400);
  }
</style>
