<!--
@component
The zones of the task and the route through the centers of its points. It also marks the legs that the preview of a new
point changes.
-->

<script lang="ts">
  import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

  import { FillLayer, GeoJSONSource, LineLayer } from 'svelte-maplibre-gl';

  import { COLOR_SLATE_600, COLOR_WHITE } from './colors.generated';
  import { previewLines, routeCoordinates } from './task-route';
  import { zoneFeatures } from './task-zones';

  type Props = {
    points: TaskPoint[];
    /** The zones of the rule set. The map shows no zones without this. */
    zones?: RuleSetZones;
    /** The ID of the point with the open details, or `null` without such a point. Its zone stands out. */
    selectedId: number | null;
    /** The ID of the next point, or `null` when its zone has no thicker line. */
    nextId: number | null;
    /** The ID of the point that is not inserted yet, or `null` without such a point. */
    previewedId: number | null;
    /** Hides the route and the preview, because the map shows the route in flight instead. */
    zonesOnly: boolean;
    beforeId: string;
  };
  let { points, zones, selectedId, nextId, previewedId, zonesOnly, beforeId }: Props = $props();
  const coordinates = $derived(routeCoordinates(points));
</script>

{#if zones && points.length}
  <!-- With simplified rings, small gaps would show between the bands of a fade. -->
  <GeoJSONSource
    id="task-zones"
    data={zoneFeatures(points, zones, { selectedId, nextId })}
    tolerance={0}
  >
    <!-- Antialiasing would draw a line at the edge of each band. The outlines cover all other edges. -->
    <FillLayer
      id="task-zone-fill"
      {beforeId}
      filter={['==', ['geometry-type'], 'Polygon']}
      paint={{
        'fill-antialias': false,
        'fill-color': '#6366f1',
        'fill-opacity': ['*', ['get', 'opacity'], ['case', ['get', 'selected'], 0.3, 0.1]],
      }}
    />
    <LineLayer
      id="task-zone-outline"
      {beforeId}
      filter={['any', ['get', 'outlined'], ['!=', ['geometry-type'], 'Polygon']]}
      paint={{
        'line-color': '#6366f1',
        'line-opacity': ['get', 'opacity'],
        'line-width': ['case', ['any', ['get', 'selected'], ['get', 'next']], 4, 2],
      }}
    />
  </GeoJSONSource>
{/if}

{#if !zonesOnly && coordinates.length >= 2}
  <GeoJSONSource id="task-route" data={{ type: 'LineString', coordinates }}>
    <LineLayer
      id="task-route-line"
      {beforeId}
      paint={{ 'line-color': '#6366f1', 'line-width': 3 }}
    />
  </GeoJSONSource>

  <GeoJSONSource id="task-preview" data={previewLines(points, previewedId)}>
    <!-- Below the route, because another leg can be at the same place, as in an out-and-return task. -->
    <LineLayer
      id="task-preview-removed"
      beforeId="task-route-line"
      filter={['==', ['get', 'change'], 'removed']}
      paint={{ 'line-color': COLOR_SLATE_600, 'line-width': 3, 'line-dasharray': [1, 1.5] }}
    />
    <!-- White gaps on the route make a new leg dashed. -->
    <LineLayer
      id="task-preview-added"
      {beforeId}
      filter={['==', ['get', 'change'], 'added']}
      paint={{ 'line-color': COLOR_WHITE, 'line-width': 4, 'line-dasharray': [1.5, 2] }}
    />
  </GeoJSONSource>
{/if}
