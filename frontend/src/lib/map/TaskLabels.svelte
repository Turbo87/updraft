<!--
@component
The labels of the task in the task editor: a circle with the role at each point, the name of
each waypoint, and the length, the share, and the dot of each leg.
-->

<script lang="ts">
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

  import { CircleLayer, GeoJSONSource, SymbolLayer } from 'svelte-maplibre-gl';

  import { FONT_BOLD } from './basemap-style';
  import {
    COLOR_AMBER_400,
    COLOR_INDIGO_600,
    COLOR_INDIGO_950,
    COLOR_WHITE,
  } from './colors.generated';
  import {
    circleZoom,
    LEG_DOT_EDGE,
    LEG_DOT_RADIUS,
    legDotFeatures,
    legLabels,
    POINT_CIRCLE_EDGE,
    POINT_CIRCLE_RADIUS,
    pointLabels,
  } from './task-labels';

  type Props = {
    points: TaskPoint[];
    /** The zones of the rule set, which the length of the last leg needs. */
    zones: RuleSetZones;
    distanceUnit: DistanceUnit;
    /** The zoom of the map. It decides which points share a circle. */
    zoom: number;
    /** Whether the legs have dots that insert a point. */
    showDots: boolean;
    /** The ID of the point that has a ring, such as a dragged one. */
    markedId: number | null;
  };

  let { points, zones, distanceUnit, zoom, showDots, markedId }: Props = $props();

  const zoomStep = $derived(circleZoom(zoom));

  const TEXT_PAINT = {
    'text-color': COLOR_INDIGO_950,
    'text-halo-color': COLOR_WHITE,
    'text-halo-width': 2,
  };
</script>

<!--
MapLibre places the texts of the upper layers first. The names thus avoid the circles, and the texts of
the legs avoid both.
-->
<GeoJSONSource id="task-legs" data={legLabels(points, zones, distanceUnit)}>
  <SymbolLayer
    id="task-leg-labels"
    layout={{
      'text-field': ['get', 'text'],
      'text-font': FONT_BOLD,
      'text-size': 14,
      'text-variable-anchor': ['left', 'right', 'top', 'bottom'],
      'text-radial-offset': 1.1,
      'text-padding': 4,
    }}
    paint={TEXT_PAINT}
  />
</GeoJSONSource>

<!-- Without dots, the layer stays, so that it keeps its place below the circles. -->
<GeoJSONSource id="task-leg-dots" data={legDotFeatures(showDots ? points : [], zoomStep)}>
  <CircleLayer
    id="task-leg-dots"
    paint={{
      'circle-radius': LEG_DOT_RADIUS,
      'circle-color': COLOR_WHITE,
      'circle-stroke-color': COLOR_INDIGO_600,
      'circle-stroke-width': LEG_DOT_EDGE,
    }}
  />
</GeoJSONSource>

<GeoJSONSource id="task-points" data={pointLabels(points, zoomStep, markedId)}>
  <SymbolLayer
    id="task-point-names"
    layout={{
      'text-field': ['get', 'name'],
      'text-font': FONT_BOLD,
      'text-size': 14,
      'text-max-width': 9,
      'text-variable-anchor': ['top', 'bottom', 'left', 'right'],
      'text-radial-offset': 1.6,
    }}
    paint={TEXT_PAINT}
  />
  <CircleLayer
    id="task-point-ring"
    filter={['has', 'marked']}
    paint={{
      'circle-radius': 24,
      'circle-color': COLOR_AMBER_400,
      'circle-opacity': 0.75,
    }}
  />
  <CircleLayer
    id="task-point-circles"
    layout={{ 'circle-sort-key': ['case', ['has', 'marked'], 1, 0] }}
    paint={{
      'circle-radius': POINT_CIRCLE_RADIUS,
      'circle-color': COLOR_INDIGO_600,
      'circle-stroke-color': COLOR_WHITE,
      'circle-stroke-width': POINT_CIRCLE_EDGE,
    }}
  />
  <SymbolLayer
    id="task-point-symbols"
    layout={{
      'text-field': ['get', 'symbol'],
      'text-font': FONT_BOLD,
      'text-size': ['case', ['>', ['length', ['get', 'symbol']], 2], 12, 16],
      'text-allow-overlap': true,
      // The other texts avoid the complete circle.
      'text-padding': 8,
    }}
    paint={{ 'text-color': COLOR_WHITE }}
  />
</GeoJSONSource>
