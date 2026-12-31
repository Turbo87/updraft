<!--
@component
The route in flight of an AAT with the marks of its targets and the lines of equal distance. It has sources of its own,
because the places change with each position, and the zones of the task do not.

A manual target has a larger mark with a padlock. This mark is above the waypoints, so that the padlock stays readable.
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
    beforeId: string;
    /** The layer above the marks of the manual targets. */
    manualBeforeId: string;
  };
  let { route, guidesToTask, beforeId, manualBeforeId }: Props = $props();

  const IF_MANUAL: ExpressionSpecification = ['get', 'manual'];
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

<GeoJSONSource id="task-targets" data={targetMarks(route, guidesToTask)}>
  <CircleLayer
    id="task-target-marks"
    filter={['!', IF_MANUAL]}
    {beforeId}
    paint={{
      'circle-radius': 6,
      'circle-color': '#6366f1',
      'circle-stroke-width': 2,
      'circle-stroke-color': COLOR_WHITE,
    }}
  />
  <!-- The mark covers the marker of the navigation target. -->
  <CircleLayer
    id="manual-target-marks"
    filter={IF_MANUAL}
    beforeId={manualBeforeId}
    paint={{
      'circle-radius': 10,
      'circle-color': ['case', ['get', 'next'], '#d946ef', '#6366f1'],
      'circle-stroke-width': 2.5,
      'circle-stroke-color': COLOR_WHITE,
    }}
  />
  <SymbolLayer
    id="manual-target-locks"
    filter={IF_MANUAL}
    beforeId={manualBeforeId}
    layout={{
      'icon-image': 'updraft-sdf:lock',
      'icon-allow-overlap': true,
      'icon-ignore-placement': true,
    }}
    paint={{ 'icon-color': COLOR_WHITE }}
  />
</GeoJSONSource>
