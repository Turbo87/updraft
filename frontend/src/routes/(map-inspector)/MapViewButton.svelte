<!--
@component
Changes the map between the whole flight of the open traffic target and both gliders. It is above a
bottom sheet, or in the corner of the map beside a side panel.
-->

<script lang="ts">
  import type { Map as MapLibreMap } from 'maplibre-gl';

  import MapOverlayControl from '#lib/MapOverlayControl.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    map: MapLibreMap;
    /** The screen area that the sheet covers, in CSS pixels from the bottom and the left edge. */
    inset: { bottom: number; left: number };
    /** Whether the map shows the whole flight. */
    wholeFlight: boolean;
    onClick: () => void;
  };

  let { map, inset, wholeFlight, onClick }: Props = $props();

  let screenWidth = $state(0);
  /** The width of the infoboxes beside the map in landscape, in CSS pixels. */
  const besideMap = $derived.by(() => {
    // A rotation of the screen also changes the inset.
    void inset;
    return Math.max(0, screenWidth - map.getContainer().getBoundingClientRect().right);
  });
</script>

<svelte:window bind:innerWidth={screenWidth} />

<div
  style:right="calc(1rem + max({besideMap}px, var(--safe-area-right)))"
  style:bottom="calc(0.75rem + max({inset.bottom}px, var(--safe-area-bottom)))"
>
  <MapOverlayControl
    icon={wholeFlight ? 'i-mdi-arrow-collapse-all' : 'i-mdi-map-marker-path'}
    label={wholeFlight ? m.traffic_show_gliders() : m.traffic_show_flight()}
    {onClick}
  />
</div>

<style>
  div {
    position: absolute;
    pointer-events: auto;
    transition: bottom var(--duration-base) var(--ease-standard);
  }

  @media (prefers-reduced-motion: reduce) {
    div {
      transition: none;
    }
  }
</style>
