<script lang="ts">
  import type { DerivedWindInstruments } from '#lib/protocol/generated/DerivedWindInstruments.js';
  import type { HillshadeDirection } from '#lib/protocol/generated/HillshadeDirection.js';
  import type { SolarPositionInstruments } from '#lib/protocol/generated/SolarPositionInstruments.js';

  import { convertFileSrc } from '@tauri-apps/api/core';
  import { ColorReliefLayer, HillshadeLayer, RasterDEMTileSource } from 'svelte-maplibre-gl';

  import { hillshadeLighting } from './terrain-style';

  type Props = {
    generation: number;
    hillshadeDirection: HillshadeDirection;
    wind: DerivedWindInstruments | null;
    solarPosition: SolarPositionInstruments | null;
  };

  let { generation, hillshadeDirection, wind, solarPosition }: Props = $props();

  /** The camera zoom from which MapLibre uses the tiles of the files, which start at level 7. */
  const OVERVIEW_MAX_ZOOM = 5.5;

  const terrainUrl = $derived(`${convertFileSrc('terrain', 'updraft')}/${generation}`);
  const lighting = $derived(hillshadeLighting(hillshadeDirection, { wind, solarPosition }));
</script>

{#snippet reliefLayers(source: string, maxzoom?: number)}
  <ColorReliefLayer
    id={`${source}-color-relief`}
    beforeId="water"
    {maxzoom}
    paint={{
      'color-relief-opacity': 0.5,
      'color-relief-color': [
        'interpolate',
        ['linear'],
        ['elevation'],
        0,
        '#FFFFFF',
        30,
        '#FFFFFF',
        80,
        '#F5F5F0',
        350,
        '#F0F3E0',
        500,
        '#ededc7',
        1050,
        '#f2e0b1',
        1800,
        '#e0c8a8',
        2300,
        '#DAB3A8',
        3100,
        '#CFD7D1',
        3800,
        '#F5F5F5',
        6000,
        '#C6E7F7',
        9000,
        '#DCDCFF',
      ],
    }}
  />
  <HillshadeLayer
    id={`${source}-hillshade`}
    beforeId="waterway"
    {maxzoom}
    paint={{
      ...lighting,
      'hillshade-method': 'igor',
      'hillshade-shadow-color': 'rgba(0, 0, 0, 0.65)',
    }}
  />
{/snippet}

<RasterDEMTileSource
  id="terrain"
  tiles={[`${terrainUrl}/{z}/{x}/{y}.webp`]}
  url={`${terrainUrl}/metadata.json`}
>
  {@render reliefLayers('terrain')}
</RasterDEMTileSource>
<RasterDEMTileSource
  id="terrain-overview"
  tiles={[`${terrainUrl}/overview/{z}/{x}/{y}.webp`]}
  url={`${terrainUrl}/overview/metadata.json`}
>
  {@render reliefLayers('terrain-overview', OVERVIEW_MAX_ZOOM)}
</RasterDEMTileSource>
