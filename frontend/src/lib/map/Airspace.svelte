<script lang="ts">
  import type { GeoJSONSourceSpecification, LineLayerSpecification } from 'maplibre-gl';

  import { FillLayer, GeoJSONSource, LineLayer } from 'svelte-maplibre-gl';

  import {
    AIRSPACE_TYPE,
    bandColor,
    bandOpacity,
    blueZoneTypes,
    dottedTypes,
    hasBand,
    longDashTypes,
    outlineCap,
    outlineColor,
    outlineDashArray,
    outlineOpacity,
    outlineWidth,
    restrictedBandTypes,
    zoneBandTypes,
  } from './airspace-style';

  type Props = {
    data: GeoJSONSourceSpecification['data'];
    beforeId: string;
  };

  let { data, beforeId }: Props = $props();

  const outlinePaint: NonNullable<LineLayerSpecification['paint']> = {
    'line-color': outlineColor,
    'line-width': outlineWidth,
    'line-opacity': outlineOpacity,
    'line-dasharray': outlineDashArray,
  };
  const bandPaint: NonNullable<LineLayerSpecification['paint']> = {
    'line-color': bandColor,
    'line-opacity': bandOpacity,
    'line-width': [
      'interpolate',
      ['linear'],
      ['zoom'],
      6,
      0,
      8,
      ['match', ['get', 'type'], AIRSPACE_TYPE.GLIDING_SECTOR, 10, 7],
    ],
    'line-offset': [
      'interpolate',
      ['linear'],
      ['zoom'],
      6,
      0,
      8,
      ['match', ['get', 'type'], AIRSPACE_TYPE.GLIDING_SECTOR, 5, 3.5],
    ],
  };
</script>

<GeoJSONSource id="airspace" maxzoom={24} promoteId="id" {data}>
  <FillLayer id="airspace-hit" {beforeId} paint={{ 'fill-opacity': 0 }} />
  <LineLayer
    id="airspace-inner-band"
    {beforeId}
    filter={hasBand}
    layout={{
      'line-sort-key': ['match', ['get', 'type'], restrictedBandTypes, 2, zoneBandTypes, 0, 1],
    }}
    paint={bandPaint}
  />
  <LineLayer
    id="airspace-outline"
    {beforeId}
    layout={{
      'line-cap': outlineCap,
      'line-sort-key': [
        'match',
        ['get', 'type'],
        dottedTypes,
        4,
        AIRSPACE_TYPE.TRANSPONDER_MANDATORY_ZONE,
        3,
        blueZoneTypes,
        2,
        longDashTypes,
        1,
        0,
      ],
    }}
    paint={outlinePaint}
  />
</GeoJSONSource>
