<!--
@component
A result row that opens the details of an area of an AAT. It shows the number, the name, and the zone of the area.
-->

<script lang="ts">
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';

  import { resolve } from '$app/paths';

  import { m } from '#lib/paraglide/messages.js';
  import { zoneOf, zoneText } from '#lib/task/zones.js';
  import { pointName } from '../../../../task/free-point';
  import PointBadge from '../../../../task/PointBadge.svelte';

  type Props = {
    task: Pick<PublishedTask, 'points' | 'zones'>;
    /** The index of the area in the route, from 1 for the first area. */
    index: number;
  };

  let { task, index }: Props = $props();

  const count = $derived(task.points.length);
  const point = $derived(task.points[index]);
  const zone = $derived(zoneText(zoneOf(point, index, count, task.zones)));
</script>

<a href={resolve('/(map-inspector)/areas/[id]', { id: String(point.id) })}>
  <PointBadge {index} {count} />
  <span class="text">
    <span class="name">{pointName(point)}</span>
    <span class="detail">{m.task_area({ number: index })} · {zone}</span>
  </span>
</a>

<style>
  a {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-4);
    color: var(--color-text);
    text-decoration: none;
  }

  a:active {
    background: var(--color-control-surface-pressed);
  }

  a:focus-visible {
    outline-offset: -2px;
  }

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .name,
  .detail {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name {
    font: var(--text-row-label);
  }

  .detail {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }
</style>
