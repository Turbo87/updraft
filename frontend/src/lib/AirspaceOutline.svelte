<script lang="ts">
  import type { Geometry } from 'geojson';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';

  import { airspaceOutline } from '#lib/airspace-outline.js';
  import { airspaceBand, airspaceOutlineColor } from '#lib/map/airspace-style.js';

  type Props = {
    /** The full airspace geometry. Only polygons and multipolygons have an outline. */
    geometry: Geometry;
    /** The airspace type, which selects the map outline and band. */
    type: number;
    /** The ICAO class of the airspace, which selects whether the map draws a band. */
    icaoClass: number;
    /** The selected position, which the icon marks. */
    position: LatLon;
  };

  let { geometry, type, icaoClass, position }: Props = $props();

  const outline = $derived(airspaceOutline(geometry, position));
  const color = $derived(airspaceOutlineColor(type));
  const band = $derived(airspaceBand(type, icaoClass));
</script>

{#if outline}
  <svg class="airspace-outline" aria-hidden="true" viewBox="0 0 100 100">
    <path
      d={outline.path}
      fill={band?.color ?? 'none'}
      fill-opacity={band?.opacity}
      stroke={color}
      stroke-linejoin="round"
      stroke-width="7"
    />
    <circle class="point" cx={outline.point[0]} cy={outline.point[1]} r="9" />
  </svg>
{/if}

<style>
  .airspace-outline {
    display: block;
    flex: none;
    inline-size: var(--airspace-outline-size, 1em);
    block-size: var(--airspace-outline-size, 1em);
    overflow: visible;
  }

  /* The same color as the selection marker on the map. */
  .point {
    fill: var(--color-fuchsia-600);
    stroke: var(--color-card-surface);
    stroke-width: 4;
  }
</style>
