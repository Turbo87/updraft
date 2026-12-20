<script lang="ts">
  import type { GeoJSONSource as MapLibreGeoJSONSource } from 'maplibre-gl';
  import type { TrailColorMode } from '#lib/protocol/generated/TrailColorMode.js';
  import type { TrailStore } from '#lib/stores/trail.svelte.js';

  import { GeoJSONSource, LineLayer, SymbolLayer } from 'svelte-maplibre-gl';

  import { SourceUpdates } from './source-updates';
  import {
    ENGINE_COLOR,
    TRAIL_HALO_COLOR,
    TRAIL_HALO_WIDTH,
    trailColor,
    trailTranslate,
  } from './trail';

  /** The markers would hide too much of the trail at a lower zoom. */
  const ENGINE_MARKER_MIN_ZOOM = 10;

  type Props = {
    trail: TrailStore;
    colorMode: TrailColorMode;
  };

  let { trail, colorMode }: Props = $props();
  let color = $derived(trailColor(colorMode, trail));
  let translate = $derived(trailTranslate(trail.translation));

  let source: MapLibreGeoJSONSource | undefined = $state();

  $effect(() => {
    if (!source) return;

    let updates = new SourceUpdates(source, 'Trail', () => trail.segments.featureCollection());
    // The source misses the diffs that arrive before it exists.
    updates.rebuild();
    let unsubscribe = trail.subscribe((diff) => updates.update(diff));
    return () => {
      unsubscribe();
      updates.stop();
    };
  });
</script>

<!-- Simplification drops whole lines that are shorter than `tolerance`. -->
<GeoJSONSource
  id="trail"
  maxzoom={24}
  tolerance={0}
  data={{ type: 'FeatureCollection', features: [] }}
  bind:source
>
  <LineLayer
    id="trail-halo"
    layout={{ 'line-cap': 'round', 'line-join': 'round' }}
    paint={{
      'line-color': TRAIL_HALO_COLOR,
      'line-translate': translate,
      'line-width': TRAIL_HALO_WIDTH,
    }}
  />
  <LineLayer
    id="trail"
    layout={{ 'line-cap': 'round', 'line-join': 'round' }}
    paint={{ 'line-color': color, 'line-translate': translate, 'line-width': 3 }}
  />
  <!-- MapLibre puts the symbol of a line at its first point. -->
  <SymbolLayer
    id="trail-engine-markers"
    minzoom={ENGINE_MARKER_MIN_ZOOM}
    filter={['!=', ['get', 'engineMarker'], null]}
    layout={{
      'icon-image': [
        'match',
        ['get', 'engineMarker'],
        'start',
        'updraft-sdf:airfield-bg',
        'updraft-sdf:engine-stop',
      ],
      'icon-size': ['match', ['get', 'engineMarker'], 'start', 0.7, 1],
      'icon-allow-overlap': true,
      'icon-ignore-placement': true,
    }}
    paint={{
      'icon-color': '#ffffff',
      'icon-halo-color': ENGINE_COLOR,
      'icon-halo-width': 2.5,
      'icon-translate': translate,
    }}
  />
  <SymbolLayer
    id="trail-engine-icons"
    minzoom={ENGINE_MARKER_MIN_ZOOM}
    filter={['==', ['get', 'engineMarker'], 'start']}
    layout={{
      'icon-image': 'updraft-sdf:engine',
      'icon-allow-overlap': true,
      'icon-ignore-placement': true,
    }}
    paint={{ 'icon-color': ENGINE_COLOR, 'icon-translate': translate }}
  />
</GeoJSONSource>
