<!--
@component
Shows where a traffic target flew today at a low zoom, as a magenta line without circles. The line
is darker toward the glider, and marks show the takeoff, the hours, and the direction of the flight.
-->

<script lang="ts">
  import type { ExpressionSpecification, SymbolLayerSpecification } from 'maplibre-gl';
  import type { WeglideFlight } from '#lib/client/index.js';
  import type { FittedRoute, RouteLines } from './flight-route';
  import type { FlightTrack } from './flight-track.svelte';

  import { CircleLayer, GeoJSONSource, LineLayer, SymbolLayer } from 'svelte-maplibre-gl';

  import { getLocale } from '#lib/paraglide/runtime.js';
  import { FONT_BOLD } from './basemap-style';
  import {
    COLOR_FUCHSIA_400,
    COLOR_FUCHSIA_600,
    COLOR_FUCHSIA_900,
    COLOR_FUCHSIA_950,
    COLOR_SLATE_400,
    COLOR_SLATE_500,
    COLOR_SLATE_600,
    COLOR_WHITE,
  } from './colors.generated';
  import { LABEL_LINE_HEIGHT, LABEL_SIZE, MAX_LABEL_WIDTH, routeMarks } from './route-marks';

  type Props = {
    track: FlightTrack;
    /** The whole route in the map area. */
    overview: FittedRoute;
    /** The flight with the takeoff, or `undefined` while it is not known. */
    flight: WeglideFlight | undefined;
    /** Whether the route is grey, so that it does not compete with a warning. */
    muted: boolean;
    /** Returns the opacity of the route at each zoom, for its opacity at a low zoom. */
    fade: (opacity: number) => ExpressionSpecification;
    /** The route is not visible from this zoom on. */
    maxZoom: number;
    beforeId: string;
    /** The layer above the marks. */
    marksBeforeId: string;
  };

  let { track, overview, flight, muted, fade, maxZoom, beforeId, marksBeforeId }: Props = $props();

  /**
   * Farther out, the marks are too close to each other. The view of the whole flight is
   * often below `overview.zoom`, because it also shows the ownship.
   */
  const OVERVIEW_ZOOM_DISTANCE = 1.2;
  const minZoom = $derived(Math.max(0, overview.zoom - OVERVIEW_ZOOM_DISTANCE));

  // Each refresh of the flight is a new object, but the takeoff stays the same.
  const takeoffTime = $derived(flight?.takeoffUnixMilliseconds);
  const airfield = $derived(flight?.airfield ?? null);
  const marks = $derived.by(() => {
    let takeoff =
      takeoffTime === undefined ? null : { takeoffUnixMilliseconds: takeoffTime, airfield };
    return routeMarks(overview, takeoff, getLocale());
  });

  const LINE_LAYOUT = { 'line-join': 'round', 'line-cap': 'round' } as const;
  const IN_GAP: ExpressionSpecification = ['get', 'inGap'];
  const color = $derived<ExpressionSpecification>([
    'interpolate',
    ['linear'],
    ['get', 'progress'],
    0,
    muted ? COLOR_SLATE_400 : COLOR_FUCHSIA_400,
    0.5,
    muted ? COLOR_SLATE_500 : COLOR_FUCHSIA_600,
    1,
    muted ? COLOR_SLATE_600 : COLOR_FUCHSIA_900,
  ]);
  const markColor = $derived(muted ? COLOR_SLATE_600 : COLOR_FUCHSIA_950);
  const labelLayout = {
    'text-field': ['get', 'text'],
    'text-font': FONT_BOLD,
    'text-size': LABEL_SIZE,
    'text-line-height': LABEL_LINE_HEIGHT / LABEL_SIZE,
    'text-max-width': MAX_LABEL_WIDTH / LABEL_SIZE,
    'text-justify': 'auto',
    'text-anchor': ['get', 'anchor'],
    'text-offset': ['get', 'offset'],
  } as const satisfies SymbolLayerSpecification['layout'];
  const labelPaint = $derived({
    'text-color': markColor,
    'text-halo-color': COLOR_WHITE,
    'text-halo-width': 2,
  });

  function ofKind(kind: 'takeoff' | 'hour' | 'arrow'): ExpressionSpecification {
    return ['==', ['get', 'kind'], kind];
  }
</script>

<!-- The live positions have their own source, because each report changes them. -->
{@render lines('flight-route', track.recordedRouteLines)}
{@render lines('flight-route-live', track.liveRouteLines)}

<GeoJSONSource id="flight-route-marks" maxzoom={24} data={marks}>
  <SymbolLayer
    id="flight-route-arrows"
    beforeId={marksBeforeId}
    minzoom={minZoom}
    maxzoom={maxZoom}
    filter={ofKind('arrow')}
    layout={{
      'icon-image': 'updraft-sdf:route-arrow',
      'icon-rotate': ['get', 'degrees'],
      'icon-rotation-alignment': 'map',
      'icon-allow-overlap': true,
      'icon-ignore-placement': true,
    }}
    paint={{
      'icon-color': muted ? COLOR_SLATE_600 : COLOR_FUCHSIA_900,
      'icon-halo-color': COLOR_WHITE,
      'icon-halo-width': 1.5,
      'icon-opacity': fade(1),
    }}
  />
  <CircleLayer
    id="flight-route-hours"
    beforeId={marksBeforeId}
    minzoom={minZoom}
    maxzoom={maxZoom}
    filter={ofKind('hour')}
    paint={{
      'circle-radius': 3.5,
      'circle-color': COLOR_WHITE,
      'circle-opacity': fade(1),
      'circle-stroke-color': markColor,
      'circle-stroke-width': 2,
      'circle-stroke-opacity': fade(1),
    }}
  />
  <!-- The airfield also helps close up, so the takeoff shows at each zoom. -->
  <CircleLayer
    id="flight-route-takeoff"
    beforeId={marksBeforeId}
    filter={ofKind('takeoff')}
    paint={{
      'circle-radius': 5,
      'circle-color': markColor,
      'circle-stroke-color': COLOR_WHITE,
      'circle-stroke-width': 2,
    }}
  />
  <SymbolLayer
    id="flight-route-hour-labels"
    beforeId={marksBeforeId}
    minzoom={minZoom}
    maxzoom={maxZoom}
    filter={ofKind('hour')}
    layout={labelLayout}
    paint={{ ...labelPaint, 'text-opacity': fade(1) }}
  />
  <SymbolLayer
    id="flight-route-takeoff-label"
    beforeId={marksBeforeId}
    filter={ofKind('takeoff')}
    layout={{ ...labelLayout, 'text-allow-overlap': true }}
    paint={labelPaint}
  />
</GeoJSONSource>

{#snippet lines(id: string, data: RouteLines)}
  <!-- Simplification drops whole lines that are shorter than `tolerance`. -->
  <GeoJSONSource {id} maxzoom={24} tolerance={0} {data}>
    <LineLayer
      id={`${id}-halo`}
      {beforeId}
      filter={['!', IN_GAP]}
      layout={LINE_LAYOUT}
      paint={{ 'line-color': COLOR_WHITE, 'line-width': 6, 'line-opacity': fade(0.8) }}
    />
    <LineLayer
      id={`${id}-gaps`}
      {beforeId}
      filter={IN_GAP}
      layout={LINE_LAYOUT}
      paint={{
        'line-color': color,
        'line-width': 3,
        'line-dasharray': [0, 2.2],
        'line-opacity': fade(1),
      }}
    />
    <LineLayer
      {id}
      {beforeId}
      filter={['!', IN_GAP]}
      layout={LINE_LAYOUT}
      paint={{ 'line-color': color, 'line-width': 3, 'line-opacity': fade(1) }}
    />
  </GeoJSONSource>
{/snippet}
