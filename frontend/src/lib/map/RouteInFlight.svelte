<!--
@component
The route in flight of an AAT with the marks of its targets and the lines of equal distance. It has sources of its own,
because the places change with each position, and the zones of the task do not.

A manual target has a larger mark with a padlock, and the target of the area with the open details has one with a ring.
These marks are above the waypoints, so that no waypoint covers them.
-->

<script lang="ts">
  import type { ExpressionSpecification } from 'maplibre-gl';
  import type { RouteInFlight } from './route-in-flight';

  import { CircleLayer, GeoJSONSource, LineLayer, SymbolLayer } from 'svelte-maplibre-gl';

  import { COLOR_WHITE } from './colors.generated';
  import { equalDistanceLines, targetMarks } from './route-in-flight';

  type Props = {
    route: RouteInFlight;
    /** Whether the task is the primary navigation target. */
    guidesToTask: boolean;
    /** The ID of the area whose details are open, or `null` without such an area. */
    selectedId: number | null;
    beforeId: string;
    /** The layer above the large marks. */
    largeBeforeId: string;
  };
  let { route, guidesToTask, selectedId, beforeId, largeBeforeId }: Props = $props();

  const IF_LARGE: ExpressionSpecification = ['any', ['get', 'manual'], ['get', 'selected']];
  const LARGE_COLOR: ExpressionSpecification = ['case', ['get', 'next'], '#d946ef', '#6366f1'];
</script>

<GeoJSONSource id="equal-distance" data={equalDistanceLines(route)}>
  <LineLayer
    id="equal-distance-lines"
    {beforeId}
    paint={{ 'line-color': '#6366f1', 'line-width': 2, 'line-dasharray': [4, 3] }}
  />
</GeoJSONSource>

<GeoJSONSource id="route-in-flight" data={{ type: 'LineString', coordinates: route.places }}>
  <LineLayer
    id="route-in-flight-line"
    {beforeId}
    paint={{ 'line-color': '#6366f1', 'line-width': 3 }}
  />
</GeoJSONSource>

<GeoJSONSource id="task-targets" data={targetMarks(route, guidesToTask, selectedId)}>
  <CircleLayer
    id="task-target-marks"
    filter={['!', IF_LARGE]}
    {beforeId}
    paint={{
      'circle-radius': 6,
      'circle-color': '#6366f1',
      'circle-stroke-width': 2,
      'circle-stroke-color': COLOR_WHITE,
    }}
  />
  <CircleLayer
    id="selected-target-ring"
    filter={['get', 'selected']}
    beforeId={largeBeforeId}
    paint={{
      'circle-radius': 20,
      'circle-color': LARGE_COLOR,
      'circle-opacity': 0.25,
      'circle-stroke-width': 3,
      'circle-stroke-color': LARGE_COLOR,
    }}
  />
  <!-- The mark covers the marker of the navigation target. -->
  <CircleLayer
    id="large-target-marks"
    filter={IF_LARGE}
    beforeId={largeBeforeId}
    paint={{
      'circle-radius': 10,
      'circle-color': LARGE_COLOR,
      'circle-stroke-width': 2.5,
      'circle-stroke-color': COLOR_WHITE,
    }}
  />
  <SymbolLayer
    id="manual-target-locks"
    filter={['get', 'manual']}
    beforeId={largeBeforeId}
    layout={{
      'icon-image': 'updraft-sdf:lock',
      'icon-allow-overlap': true,
      'icon-ignore-placement': true,
    }}
    paint={{ 'icon-color': COLOR_WHITE }}
  />
</GeoJSONSource>
