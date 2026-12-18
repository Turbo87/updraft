<script lang="ts">
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';

  import { onMount } from 'svelte';
  import { getMapContext } from 'svelte-maplibre-gl';

  import { OwnshipLayer } from './ownship-layer';

  type Props = { position: LatLon; trackDegrees: number | null };

  let { position, trackDegrees }: Props = $props();

  const mapContext = getMapContext();
  const layer = new OwnshipLayer();

  $effect(() => layer.move(position, trackDegrees ?? 0));

  onMount(() => {
    let map = mapContext.map;

    function addLayer() {
      if (!map?.getLayer(layer.id)) mapContext.addLayer(layer);
    }

    // The other layer components add their layers in a microtask. This keeps the
    // ownship above them.
    queueMicrotask(addLayer);
    // A new style has no custom layers, for example after the loss of the WebGL context.
    map?.on('style.load', addLayer);
    return () => {
      map?.off('style.load', addLayer);
      mapContext.removeLayer(layer.id);
    };
  });
</script>
