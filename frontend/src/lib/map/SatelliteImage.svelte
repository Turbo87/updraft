<!--
@component
Shows the loaded tiles of one satellite image.

Each tile is an image source. A raster source would request tiles that are not
loaded yet, and it does not repeat a failed request. After a change of the time,
the old image stays until all tiles of the new one are ready. All tiles then
change in the same frame, so the map never mixes tiles of different times.
-->

<script lang="ts">
  import type { SatelliteStatus } from '#lib/client/index.js';

  import { untrack } from 'svelte';
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { getMapContext, ImageSource, RasterLayer } from 'svelte-maplibre-gl';

  import { tileCorners } from './satellite-tiles';

  type Image = NonNullable<SatelliteStatus['image']>;
  type Props = {
    image: Image;
    testMode: boolean;
  };

  let { image, testMode }: Props = $props();

  const mapContext = getMapContext();

  /** The last image that had all its tiles on the map. */
  let ready = $state.raw(untrack(() => image));
  const pending = $derived(image.unixMilliseconds !== ready.unixMilliseconds);

  const baseUrl = $derived(
    testMode ? `${window.location.origin}/satellite` : convertFileSrc('satellite', 'updraft'),
  );
  /** Borders and place names stay above the image. The blank test style has no such layers. */
  const beforeId = $derived(testMode ? undefined : 'boundary_3');

  $effect(() => {
    let { map } = mapContext;
    if (!pending || !map) {
      ready = image;
      return;
    }
    let sourceIds = image.tiles.map(([x, y]) => sourceId(image, x, y));
    // A tile that failed to load is also `loaded()`.
    function showWhenReady() {
      if (sourceIds.every((id) => map!.getSource(id)?.loaded())) ready = image;
    }
    showWhenReady();
    map.on('sourcedata', showWhenReady);
    map.on('error', showWhenReady);
    return () => {
      map.off('sourcedata', showWhenReady);
      map.off('error', showWhenReady);
    };
  });

  function sourceId({ unixMilliseconds }: Image, x: number, y: number): string {
    return `satellite-${unixMilliseconds}-${x}-${y}`;
  }
</script>

{#each pending ? [ready, image] : [image] as shown (shown.unixMilliseconds)}
  {#each shown.tiles as [x, y] (`${x}/${y}`)}
    {@const id = sourceId(shown, x, y)}
    <ImageSource
      {id}
      url="{baseUrl}/{shown.unixMilliseconds}/7/{x}/{y}"
      coordinates={tileCorners(x, y)}
    >
      <RasterLayer
        {id}
        {beforeId}
        paint={{
          'raster-fade-duration': 0,
          'raster-opacity': pending && shown === image ? 0 : 1,
          'raster-opacity-transition': { duration: 0 },
        }}
      />
    </ImageSource>
  {/each}
{/each}
