<!--
@component
Shows one image of a weather layer.

After a change of the time, the old image stays until all tiles of the new one are ready. All tiles
then change in the same frame, so the map never mixes tiles of different times.

Each satellite tile in the visible map is an image source. The tiles have different zoom levels, and a
raster source would not show a loaded tile while the map needs a lower level. Tiles can thus overlap,
and the most detailed one is on top.

The rain is a raster source. The shell renders its tiles from the blocks that it has loaded, so they
have gaps while blocks are missing. After more blocks, a new source replaces the previous one in the
same way as after a change of the time. MapLibre could also reload the tiles of a source, but it does
not free their previous textures.
-->

<script lang="ts">
  import type { Coordinates } from 'maplibre-gl';
  import type { WeatherImage, WeatherLayer, WeatherTile } from '#lib/client/index.js';

  import { untrack } from 'svelte';
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { MercatorCoordinate } from 'maplibre-gl';
  import {
    BackgroundLayer,
    getMapContext,
    ImageSource,
    RasterLayer,
    RasterTileSource,
  } from 'svelte-maplibre-gl';

  /** The zoom levels of the satellite tiles from the shell. */
  const SATELLITE_ZOOMS = [5, 6, 7];
  /**
   * The size of a tile with rain for MapLibre, which selects the zoom level of the tiles.
   *
   * With this size of 512 / √8, the level changes from 6 to 7 at map zoom 5. The images have 512 pixels.
   * A smaller size here would need more tiles and thus more memory.
   */
  const RAIN_TILE_SIZE = 181;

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
  /** The image that loads and then replaces `ready`, or `null` without a newer one. */
  let next = $state.raw<WeatherImage | null>(null);

  let bounds = $state.raw(mapContext.map?.getBounds());
  $effect(() => {
    let { map } = mapContext;
    let updateBounds = () => (bounds = map?.getBounds());
    updateBounds();
    map?.on('move', updateBounds);
    map?.on('resize', updateBounds);
    return () => {
      map?.off('move', updateBounds);
      map?.off('resize', updateBounds);
    };
  });

  const baseUrl = $derived(
    testMode ? `${window.location.origin}/${layer}` : convertFileSrc(layer, 'updraft'),
  );

  $effect.pre(() => {
    let current = image;
    untrack(() => {
      if (imageId(current) === imageId(ready)) {
        ready = current;
        next = null;
      } else if (current.unixMilliseconds !== next?.unixMilliseconds || layer === 'satellite') {
        next = current;
      }
    });
  });

  $effect(() => {
    let { map } = mapContext;
    if (!next || !map) return;
    let loading = next;
    let id = imageId(loading);
    let tileIds = loading.tiles.filter(isVisible).map((tile) => tileId(loading, tile));
    function showWhenReady() {
      // A tile that failed to load is also loaded.
      let loaded =
        layer === 'rain'
          ? map!.getSource(id) !== undefined && map!.isSourceLoaded(id)
          : tileIds.every((id) => map!.getSource(id)?.loaded());
      if (!loaded) return;
      ready = loading;
      // More blocks can have arrived in the meantime.
      next = imageId(image) === id ? null : image;
    }
    showWhenReady();
    // A loading tile can also leave the map, which causes no `sourcedata` event.
    map.on('render', showWhenReady);
    map.on('error', showWhenReady);
    return () => {
      map.off('render', showWhenReady);
      map.off('error', showWhenReady);
    };
  });

  /** Returns an ID that changes when the map must load all tiles again. */
  function imageId({ unixMilliseconds, tiles }: WeatherImage): string {
    let id = `${layer}-${unixMilliseconds}`;
    return layer === 'rain' ? `${id}-${tiles.length}` : id;
  }

  function tileId(image: WeatherImage, { zoom, x, y }: WeatherTile): string {
    return `${imageId(image)}-${zoom}-${x}-${y}`;
  }

  function isVisible(tile: WeatherTile): boolean {
    let [, northEast, , southWest] = corners(tile);
    return bounds?.intersects([southWest, northEast]) ?? false;
  }

  /** Returns the corners of a tile, clockwise from the north-west one. */
  function corners({ zoom, x, y }: WeatherTile): Coordinates {
    let corner = (x: number, y: number) =>
      new MercatorCoordinate(x / 2 ** zoom, y / 2 ** zoom).toLngLat().toArray();
    return [corner(x, y), corner(x + 1, y), corner(x + 1, y + 1), corner(x, y + 1)];
  }

  /** Returns the ID of the empty layer directly above all tiles of a zoom level. */
  function anchorId(zoom: number): string {
    return `${layer}-anchor-${zoom}`;
  }
</script>

{#if layer === 'satellite'}
  {#each SATELLITE_ZOOMS as zoom (zoom)}
    <BackgroundLayer id={anchorId(zoom)} {beforeId} layout={{ visibility: 'none' }} />
  {/each}
{/if}
{#each next ? [ready, next] : [ready] as shown (imageId(shown))}
  {let url = $derived(`${baseUrl}/${shown.unixMilliseconds}`)}
  {let paint = $derived({
    'raster-fade-duration': 0,
    'raster-opacity': shown === next ? 0 : 1,
    'raster-opacity-transition': { duration: 0 },
  })}
  {#if layer === 'rain'}
    {let id = $derived(imageId(shown))}
    <RasterTileSource
      {id}
      tiles={[`${url}/{z}/{x}/{y}`]}
      tileSize={RAIN_TILE_SIZE}
      minzoom={6}
      maxzoom={7}
    >
      <RasterLayer {id} {beforeId} paint={{ ...paint, 'raster-resampling': 'nearest' }} />
    </RasterTileSource>
  {:else}
    {#each shown.tiles.filter(isVisible) as tile (tileId(shown, tile))}
      {let id = $derived(tileId(shown, tile))}
      <!-- Each status has new tile objects. An unchanged string or number does not cause a request. -->
      {let { zoom, x, y } = $derived(tile)}
      {let tileUrl = $derived(`${url}/${zoom}/${x}/${y}`)}
      {let coordinates = $derived(corners({ zoom, x, y }))}
      <ImageSource {id} url={tileUrl} {coordinates}>
        <RasterLayer {id} beforeId={anchorId(zoom)} {paint} />
      </ImageSource>
    {/each}
  {/if}
{/each}
