<script lang="ts">
  import type { GeoJSONSource as MapLibreGeoJSONSource } from 'maplibre-gl';
  import type { TrailColorMode } from '#lib/protocol/generated/TrailColorMode.js';
  import type { TrailStore } from '#lib/stores/trail.svelte.js';

  import { GeoJSONSource, LineLayer } from 'svelte-maplibre-gl';

  import { SourceUpdates } from './source-updates';
  import { trailColor, trailTranslate } from './trail';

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
    paint={{ 'line-color': '#ffffff', 'line-translate': translate, 'line-width': 5 }}
  />
  <LineLayer
    id="trail"
    layout={{ 'line-cap': 'round', 'line-join': 'round' }}
    paint={{ 'line-color': color, 'line-translate': translate, 'line-width': 3 }}
  />
</GeoJSONSource>
