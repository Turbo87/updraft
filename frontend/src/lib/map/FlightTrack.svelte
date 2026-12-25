<!--
@component
Shows where a traffic target flew today, in the climb colors of the traffic trails.
-->

<script lang="ts">
  import type { ExpressionSpecification } from 'maplibre-gl';
  import type { FlightTrack, FlightTrackLines } from './flight-track.svelte';

  import { GeoJSONSource, LineLayer } from 'svelte-maplibre-gl';

  import { COLOR_SLATE_500, COLOR_SLATE_600, COLOR_WHITE } from './colors.generated';
  import { NEUTRAL_CLIMB_METERS_PER_SECOND } from './traffic';
  import { climbColor } from './trail';

  type Props = {
    track: FlightTrack;
    /** Whether the lines have climb colors. Otherwise, they are grey. */
    colored: boolean;
    beforeId: string;
  };

  let { track, colored, beforeId }: Props = $props();

  const LINE_LAYOUT = { 'line-join': 'round', 'line-cap': 'round' } as const;
  const IF_GAP: ExpressionSpecification = ['==', ['get', 'kind'], 'gap'];
  const CLIMB_COLOR: ExpressionSpecification = [
    'case',
    // Level flight between sky and yellow would be green, as a road or a river.
    ['<=', ['abs', ['get', 'vario']], NEUTRAL_CLIMB_METERS_PER_SECOND],
    COLOR_SLATE_500,
    climbColor('vario'),
  ];
  // Older parts are pale instead of transparent, because overlaps of circles would be dark.
  const color = $derived<ExpressionSpecification>([
    'interpolate',
    ['linear'],
    ['get', 'strength'],
    0,
    COLOR_WHITE,
    1,
    colored ? CLIMB_COLOR : COLOR_SLATE_600,
  ]);
</script>

<!-- The live positions have their own source, because each report changes them. -->
{@render lines('flight-track', track.recordedLines)}
{@render lines('flight-track-live', track.liveLines)}

{#snippet lines(id: string, data: FlightTrackLines)}
  <!-- Simplification drops whole lines that are shorter than `tolerance`. -->
  <GeoJSONSource {id} maxzoom={24} tolerance={0} {data}>
    <LineLayer
      id={`${id}-gaps`}
      {beforeId}
      filter={IF_GAP}
      layout={LINE_LAYOUT}
      paint={{ 'line-color': COLOR_SLATE_600, 'line-width': 2.5, 'line-dasharray': [0, 2.5] }}
    />
    <LineLayer
      id={`${id}-halo`}
      {beforeId}
      filter={['!', IF_GAP]}
      layout={LINE_LAYOUT}
      paint={{ 'line-color': COLOR_WHITE, 'line-width': 4.5, 'line-opacity': 0.7 }}
    />
    <LineLayer
      {id}
      {beforeId}
      filter={['!', IF_GAP]}
      layout={LINE_LAYOUT}
      paint={{ 'line-color': color, 'line-width': 2.5 }}
    />
  </GeoJSONSource>
{/snippet}
