<!--
@component
Shows where a traffic target flew today. Close up, the track has the climb colors of the traffic
trails. Zoomed out, it is a magenta route.
-->

<script lang="ts">
  import type { ExpressionSpecification } from 'maplibre-gl';
  import type { WeglideFlight } from '#lib/client/index.js';
  import type { FlightTrack, FlightTrackLines } from './flight-track.svelte';

  import { GeoJSONSource, getMapContext, LineLayer } from 'svelte-maplibre-gl';

  import { COLOR_SLATE_500, COLOR_SLATE_600, COLOR_WHITE } from './colors.generated';
  import { fitRoute, FLIGHT_MARGIN } from './flight-route';
  import FlightRoute from './FlightRoute.svelte';
  import { NEUTRAL_CLIMB_METERS_PER_SECOND } from './traffic';
  import { climbColor } from './trail';

  type Props = {
    track: FlightTrack;
    /** Whether the lines have climb colors. Otherwise, they are grey. */
    colored: boolean;
    /** Whether the route is grey, so that it does not compete with a warning. */
    muted: boolean;
    /** The flight with the takeoff, or `undefined` while it is not known. */
    flight: WeglideFlight | undefined;
    beforeId: string;
    /** The layer above the takeoff and the hours. */
    marksBeforeId: string;
  };

  let { track, colored, muted, flight, beforeId, marksBeforeId }: Props = $props();

  /** Below this zoom, circles are only dots. */
  const MIN_CLOSE_ZOOM = 9;
  /** The zoom levels between the zoom that shows the whole flight and the climb colors. */
  const CLOSE_ZOOM_DISTANCE = 0.6;
  const FADE_ZOOM_RANGE = 0.4;

  const { map } = getMapContext();
  /** The map area for the whole flight, in CSS pixels. */
  let width = $state(0);
  let height = $state(0);
  const overview = $derived(fitRoute(track.route, { width, height }));
  /** The route changes to the climb colors from this zoom on. */
  const closeZoom = $derived(Math.max(overview.zoom + CLOSE_ZOOM_DISTANCE, MIN_CLOSE_ZOOM));
  const fadeEndZoom = $derived(closeZoom + FADE_ZOOM_RANGE);

  $effect.pre(() => {
    if (!map) return;
    let update = () => {
      let { clientWidth, clientHeight } = map.getContainer();
      let { top = 0, right = 0, bottom = 0, left = 0 } = map.getPadding();
      let margin = FLIGHT_MARGIN;
      // A small area must not make the route invisible.
      width = Math.max(100, clientWidth - left - right - margin.left - margin.right);
      height = Math.max(100, clientHeight - top - bottom - margin.top - margin.bottom);
    };
    update();
    // A new sheet size also moves the map.
    map.on('moveend', update);
    map.on('resize', update);
    return () => {
      map.off('moveend', update);
      map.off('resize', update);
    };
  });

  /** Returns an opacity that changes from `far` to `near` when the map zooms in. */
  function fade(far: number, near: number): ExpressionSpecification {
    return ['interpolate', ['linear'], ['zoom'], closeZoom, far, fadeEndZoom, near];
  }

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

<FlightRoute
  {track}
  {overview}
  {flight}
  {muted}
  fade={(opacity) => fade(opacity, 0)}
  maxZoom={fadeEndZoom}
  {beforeId}
  {marksBeforeId}
/>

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
      paint={{
        'line-color': COLOR_SLATE_600,
        'line-width': 2.5,
        'line-dasharray': [0, 2.5],
        'line-opacity': fade(0, 1),
      }}
    />
    <LineLayer
      id={`${id}-halo`}
      {beforeId}
      filter={['!', IF_GAP]}
      layout={LINE_LAYOUT}
      paint={{ 'line-color': COLOR_WHITE, 'line-width': 4.5, 'line-opacity': fade(0, 0.7) }}
    />
    <LineLayer
      {id}
      {beforeId}
      filter={['!', IF_GAP]}
      layout={LINE_LAYOUT}
      paint={{ 'line-color': color, 'line-width': 2.5, 'line-opacity': fade(0, 1) }}
    />
  </GeoJSONSource>
{/snippet}
