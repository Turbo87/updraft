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
  };

  let { index, count }: Props = $props();
</script>

<span aria-hidden="true">{pointSymbol(index, count)}</span>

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
</style>
