<script lang="ts">
  import type { Map } from 'maplibre-gl';
  import type { UpdraftClient } from '#lib/client/index.js';

  import { reportViewport } from '#lib/map-viewport.js';

  type Props = { client: UpdraftClient; map: Map };

  let { client, map }: Props = $props();

  $effect(() => {
    let currentClient = client;
    return reportViewport(map, (bounds) => {
      currentClient
        .setTrafficViewport(bounds)
        .catch((error: unknown) => console.warn('Could not update the traffic viewport', error));
    });
  });
</script>
