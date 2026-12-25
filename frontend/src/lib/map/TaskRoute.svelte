<script lang="ts">
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

  import { FillLayer, GeoJSONSource, LineLayer } from 'svelte-maplibre-gl';

  import { taskCylinder } from './task-cylinders';
  import { routeCoordinates } from './task-route';

  type Props = { points: TaskPoint[]; beforeId: string };
  let { points, beforeId }: Props = $props();
  const coordinates = $derived(routeCoordinates(points));
</script>

{#if coordinates.length}
  <GeoJSONSource
    id="task-cylinders"
    data={{ type: 'MultiPolygon', coordinates: coordinates.map((point) => [taskCylinder(point)]) }}
  >
    <FillLayer
      id="task-cylinder-fill"
      {beforeId}
      paint={{ 'fill-color': '#6366f1', 'fill-opacity': 0.1 }}
    />
    <LineLayer
      id="task-cylinder-outline"
      {beforeId}
      paint={{ 'line-color': '#6366f1', 'line-width': 2 }}
    />
  </GeoJSONSource>
{/if}

{#if coordinates.length >= 2}
  <GeoJSONSource id="task-route" data={{ type: 'LineString', coordinates }}>
    <LineLayer
      id="task-route-line"
      {beforeId}
      paint={{ 'line-color': '#6366f1', 'line-width': 3 }}
    />
  </GeoJSONSource>
{/if}
