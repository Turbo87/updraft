<script lang="ts">
  import type { Map } from 'maplibre-gl';
  import type { UpdraftClient } from '#lib/client/index.js';

  /** In follow mode the map moves with each frame, but the requests use a large margin. */
  const UPDATE_INTERVAL_MS = 1000;

  type Props = { client: UpdraftClient; map: Map };

  let { client, map }: Props = $props();

  $effect(() => {
    let currentClient = client;
    let currentMap = map;
    let timer: ReturnType<typeof setTimeout> | undefined;

    function update() {
      timer = undefined;
      let bounds = currentMap.getBounds();
      currentClient
        .setTrafficViewport([
          bounds.getWest(),
          bounds.getSouth(),
          bounds.getEast(),
          bounds.getNorth(),
        ])
        .catch((error: unknown) => console.warn('Could not update the traffic viewport', error));
    }
    function scheduleUpdate() {
      timer ??= setTimeout(update, UPDATE_INTERVAL_MS);
    }

    update();
    currentMap.on('move', scheduleUpdate);
    currentMap.on('resize', scheduleUpdate);
    return () => {
      clearTimeout(timer);
      currentMap.off('move', scheduleUpdate);
      currentMap.off('resize', scheduleUpdate);
    };
  });
</script>
