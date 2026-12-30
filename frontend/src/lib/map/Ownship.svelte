<script lang="ts">
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';

  import { mountCustomLayer } from './custom-layer';
  import { OwnshipLayer } from './ownship-layer';

  type Props = {
    position: LatLon;
    trackDegrees: number | null;
    /** The layer above the ownship. Without it, the ownship is above all layers. */
    beforeId?: string;
  };

  let { position, trackDegrees, beforeId }: Props = $props();

  const layer = new OwnshipLayer();

  $effect(() => layer.move(position, trackDegrees ?? 0));

  mountCustomLayer(layer, () => beforeId);
</script>
