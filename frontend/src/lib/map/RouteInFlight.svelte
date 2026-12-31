<!--
@component
The route in flight of an AAT with the marks of its targets. It has sources of its own, because the places change with
each position, and the zones of the task do not.
-->

<script lang="ts">
  import type { RouteInFlight } from './route-in-flight';

  import { CircleLayer, GeoJSONSource, LineLayer } from 'svelte-maplibre-gl';

  import { COLOR_WHITE } from './colors.generated';
  import { targetMarks } from './route-in-flight';

  type Props = {
    route: RouteInFlight;
    /** Whether the task is the primary navigation target. */
    guidesToTask: boolean;
    beforeId: string;
  };
  let { route, guidesToTask, beforeId }: Props = $props();
</script>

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
    {beforeId}
    paint={{
      'circle-radius': 6,
      'circle-color': '#6366f1',
      'circle-stroke-width': 2,
      'circle-stroke-color': COLOR_WHITE,
    }}
  />
</GeoJSONSource>
