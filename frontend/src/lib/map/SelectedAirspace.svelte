<!--
@component
Highlights one airspace with a thick outline on a white halo and a translucent
fill.
-->

<script lang="ts">
  import type { AirspaceFeature } from '#lib/airspace.js';

  import { FillLayer, GeoJSONSource, LineLayer } from 'svelte-maplibre-gl';

  import { bandColor, outlineColor } from './airspace-style';
  import { COLOR_WHITE } from './colors.generated';

  type Props = {
    airspace: AirspaceFeature;
    beforeId: string;
  };

  let { airspace, beforeId }: Props = $props();
</script>

<!-- MapLibre reloads a source when a filter or a data-driven style changes.
     The highlight has its own source, so that a selection does not reload all airspaces. -->
<GeoJSONSource id="selected-airspace" maxzoom={24} data={airspace}>
  <FillLayer
    id="selected-airspace-fill"
    {beforeId}
    paint={{ 'fill-color': bandColor, 'fill-opacity': 0.18 }}
  />
  <LineLayer
    id="selected-airspace-halo"
    {beforeId}
    paint={{ 'line-color': COLOR_WHITE, 'line-width': 8, 'line-opacity': 0.8 }}
  />
  <LineLayer
    id="selected-airspace-outline"
    {beforeId}
    paint={{ 'line-color': outlineColor, 'line-width': 4 }}
  />
</GeoJSONSource>
