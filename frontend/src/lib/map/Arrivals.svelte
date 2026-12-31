<script lang="ts">
  import type { Position } from 'geojson';
  import type { Map, MapEventType } from 'maplibre-gl';
  import type { MapViewport, UpdraftClient } from '#lib/client/index.js';
  import type { AltitudeUnit } from '#lib/units.js';

  import { GeoJSONSource } from 'svelte-maplibre-gl';

  import WaypointLayers from './WaypointLayers.svelte';

  /**
   * The part of the map width or height that an edge of the map can move without a new viewport.
   *
   * The shell adds a margin of 10% on each side of the viewport. The rest of this margin gives the
   * next arrivals time to load, and it covers icons that are only partly on the map.
   */
  const MAX_EDGE_SHIFT = 0.05;

  type Props = {
    client: UpdraftClient;
    map: Map;
    generation: number;
    altitudeUnit: AltitudeUnit;
    /** See `WaypointLayers`. */
    unlabeledPlaces?: Position[];
    beforeId: string;
    onReady: (ready: boolean) => void;
  };

  let { client, map, generation, altitudeUnit, unlabeledPlaces, beforeId, onReady }: Props =
    $props();
  let data = $state<string | null>(null);
  const subscriptionClient = $derived(client);
  const subscriptionMap = $derived(map);
  const catalogGeneration = $derived(generation);
  const readinessListener = $derived(onReady);

  /** Returns whether the map moved too far from the last viewport that the shell received. */
  function needsUpdate([west, south, east, north]: MapViewport, visible: MapViewport): boolean {
    let shiftX = Math.max(Math.abs(visible[0] - west), Math.abs(visible[2] - east));
    let shiftY = Math.max(Math.abs(visible[1] - south), Math.abs(visible[3] - north));
    return shiftX >= (east - west) * MAX_EDGE_SHIFT || shiftY >= (north - south) * MAX_EDGE_SHIFT;
  }

  $effect(() => {
    let currentMap = subscriptionMap;
    let currentGeneration = catalogGeneration;
    let active = true;
    let reportReady = readinessListener;
    reportReady(false);
    data = null;
    function bounds(): MapViewport {
      let bounds = currentMap.getBounds();
      return [bounds.getWest(), bounds.getSouth(), bounds.getEast(), bounds.getNorth()];
    }
    let viewport = bounds();
    let subscription = subscriptionClient.subscribeArrivals(
      viewport,
      (update) => {
        if (active && update.generation === currentGeneration) data = update.url;
      },
      (error) => {
        if (!active) return;
        data = null;
        reportReady(false);
        console.error('Arrival subscription failed', error);
      },
    );
    // The shell limits the calculations during a fast movement.
    function updateViewport() {
      let visible = bounds();
      if (!needsUpdate(viewport, visible)) return;
      viewport = visible;
      void subscription.updateViewport(viewport).catch((error: unknown) => {
        console.error('Failed to update arrival viewport', error);
      });
    }
    currentMap.on('move', updateViewport);
    function sourceLoaded(event: MapEventType['sourcedata']) {
      if (!active || !data) return;
      if (event.sourceId === 'arrivals' && event.sourceDataType === 'content') reportReady(true);
    }
    currentMap.on('sourcedata', sourceLoaded);
    return () => {
      active = false;
      currentMap.off('move', updateViewport);
      currentMap.off('sourcedata', sourceLoaded);
      reportReady(false);
      void subscription.close().catch((error: unknown) => {
        console.error('Failed to close arrival subscription', error);
      });
    };
  });
</script>

{#if data}
  <GeoJSONSource id="arrivals" {data}>
    <WaypointLayers
      id="arrival"
      arrivalUnit={altitudeUnit}
      {unlabeledPlaces}
      {beforeId}
      filter={['==', ['get', 'catalogGeneration'], generation]}
    />
  </GeoJSONSource>
{/if}
