<script lang="ts">
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';

  import { onMount } from 'svelte';
  import { getMapContext } from 'svelte-maplibre-gl';

  import { OwnshipLayer } from './ownship-layer';

  type Props = {
    position: LatLon;
    trackDegrees: number | null;
    /** The layer above the ownship. Without it, the ownship is above all layers. */
    beforeId?: string;
  };

  let { position, trackDegrees, beforeId }: Props = $props();

  const mapContext = getMapContext();
  const layer = new OwnshipLayer();

  $effect(() => layer.move(position, trackDegrees ?? 0));

  onMount(() => {
    let map = mapContext.map;
    let removed = false;

    function addLayer() {
      // The position can disappear before the microtask runs. A layer without its component would
      // stay on the map and block the layer of the next component.
      if (!removed && !map?.getLayer(layer.id)) mapContext.addLayer(layer, beforeId);
    }

    // The other layer components add their layers in a microtask. This keeps the
    // ownship above them.
    queueMicrotask(addLayer);
    // A new style has no custom layers, for example after the loss of the WebGL context.
    map?.on('style.load', addLayer);
    return () => {
      removed = true;
      map?.off('style.load', addLayer);
      mapContext.removeLayer(layer.id);
    };
  });
</script>
