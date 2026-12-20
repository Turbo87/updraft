<!--
@component
Shows the loaded tiles of one satellite image.

Each tile is an image source. A raster source would request tiles that are not
loaded yet, and it does not repeat a failed request. After a change of the time,
an image source shows the old tile until the new one is ready.
-->

<script lang="ts">
  import type { SatelliteStatus } from '#lib/client/index.js';

  import { convertFileSrc } from '@tauri-apps/api/core';
  import { ImageSource, RasterLayer } from 'svelte-maplibre-gl';

  import { tileCorners } from './satellite-tiles';

  type Props = {
    image: NonNullable<SatelliteStatus['image']>;
    testMode: boolean;
  };

  let { image, testMode }: Props = $props();

  const baseUrl = $derived(
    testMode ? `${window.location.origin}/satellite` : convertFileSrc('satellite', 'updraft'),
  );
  /** Borders and place names stay above the image. The blank test style has no such layers. */
  const beforeId = $derived(testMode ? undefined : 'boundary_3');
</script>

{#each image.tiles as [x, y] (`${x}/${y}`)}
  <ImageSource
    id="satellite-{x}-{y}"
    url="{baseUrl}/{image.unixMilliseconds}/7/{x}/{y}"
    coordinates={tileCorners(x, y)}
  >
    <RasterLayer id="satellite-{x}-{y}" {beforeId} paint={{ 'raster-fade-duration': 0 }} />
  </ImageSource>
{/each}
