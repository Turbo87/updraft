<!--
@component
Shows where a traffic target flew today at a low zoom, as a magenta line without circles. The line
is darker toward the glider, so that the pilot sees the direction of the flight.
-->

<script lang="ts">
  import type { ExpressionSpecification } from 'maplibre-gl';
  import type { RouteLines } from './flight-route';
  import type { FlightTrack } from './flight-track.svelte';

  import { GeoJSONSource, LineLayer } from 'svelte-maplibre-gl';

  import {
    COLOR_FUCHSIA_400,
    COLOR_FUCHSIA_600,
    COLOR_FUCHSIA_900,
    COLOR_SLATE_400,
    COLOR_SLATE_500,
    COLOR_SLATE_600,
    COLOR_WHITE,
  } from './colors.generated';

  type Props = {
    track: FlightTrack;
    /** Whether the route is grey, so that it does not compete with a warning. */
    muted: boolean;
    /** Returns the opacity of the route at each zoom, for its opacity at a low zoom. */
    fade: (opacity: number) => ExpressionSpecification;
    beforeId: string;
  };

  let { track, muted, fade, beforeId }: Props = $props();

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
</script>

<!-- The live positions have their own source, because each report changes them. -->
{@render lines('flight-route', track.recordedRouteLines)}
{@render lines('flight-route-live', track.liveRouteLines)}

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
