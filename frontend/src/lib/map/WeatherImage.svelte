<!--
@component
Shows the loaded tiles of one image of a weather layer.

Each tile is an image source. A raster source would request tiles that are not
loaded yet, and it does not repeat a failed request. After a change of the time,
the old image stays until all tiles of the new one are ready. All tiles then
change in the same frame, so the map never mixes tiles of different times.

Tiles of different zoom levels can overlap. The most detailed one is on top.
-->

<script lang="ts">
  import type { WeatherImage, WeatherLayer, WeatherTile } from '#lib/client/index.js';

  import { untrack } from 'svelte';
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { BackgroundLayer, getMapContext, ImageSource, RasterLayer } from 'svelte-maplibre-gl';

  /** The zoom levels of the tiles from the shell. */
  const ZOOMS: Record<WeatherLayer, number[]> = { satellite: [5, 6, 7], rain: [0] };

  type Props = {
    layer: WeatherLayer;
    image: WeatherImage;
    /** The map layer directly above the image, or `undefined` for the top of the map. */
    beforeId: string | undefined;
    testMode: boolean;
  };

  let { layer, image, beforeId, testMode }: Props = $props();

  const mapContext = getMapContext();

  /** The last image that had all its tiles on the map. */
  let ready = $state.raw(untrack(() => image));
  const pending = $derived(image.unixMilliseconds !== ready.unixMilliseconds);

  const baseUrl = $derived(
    testMode ? `${window.location.origin}/${layer}` : convertFileSrc(layer, 'updraft'),
  );

  $effect(() => {
    let { map } = mapContext;
    if (!pending || !map) {
      ready = image;
      return;
    }
    let sourceIds = image.tiles.map((tile) => sourceId(image, tile));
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

  function sourceId({ unixMilliseconds }: WeatherImage, { zoom, x, y }: WeatherTile): string {
    return `${layer}-${unixMilliseconds}-${zoom}-${x}-${y}`;
  }

  /** Returns the ID of the empty layer directly above all tiles of a zoom level. */
  function anchorId(zoom: number): string {
    return `${layer}-anchor-${zoom}`;
  }
</script>

{#each ZOOMS[layer] as zoom (zoom)}
  <BackgroundLayer id={anchorId(zoom)} {beforeId} layout={{ visibility: 'none' }} />
{/each}
{#each pending ? [ready, image] : [image] as shown (shown.unixMilliseconds)}
  {#each shown.tiles as tile (sourceId(shown, tile))}
    {let id = $derived(sourceId(shown, tile))}
    {let [west, south, east, north] = $derived(tile.bounds)}
    <ImageSource
      {id}
      url="{baseUrl}/{shown.unixMilliseconds}/{tile.zoom}/{tile.x}/{tile.y}"
      coordinates={[
        [west, north],
        [east, north],
        [east, south],
        [west, south],
      ]}
    >
      <RasterLayer
        {id}
        beforeId={anchorId(tile.zoom)}
        paint={{
          'raster-fade-duration': 0,
          // Smooth edges would show a gap between the blocks of the rain.
          'raster-resampling': layer === 'rain' ? 'nearest' : 'linear',
          'raster-opacity': pending && shown === image ? 0 : 1,
          'raster-opacity-transition': { duration: 0 },
        }}
      />
    </ImageSource>
  {/each}
{/each}
