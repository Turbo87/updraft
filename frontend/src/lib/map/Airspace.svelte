<script lang="ts">
  import type { GeoJSONSourceSpecification, LineLayerSpecification } from 'maplibre-gl';

  import { GeoJSONSource, LineLayer } from 'svelte-maplibre-gl';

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
    /** Makes the airspaces fainter, so that the selected airspace stands out. */
    dimmed: boolean;
  };

  let { data, beforeId, dimmed }: Props = $props();

  /** The part of the outline width and of the opacity that remains at zoom 4. */
  const FAR_STRENGTH = 0.4;

  const layerOpacity = $derived(dimmed ? 0.3 : 1);
  // The outlines of a whole country would otherwise hide the map below zoom 6.
  const outlinePaint = $derived<NonNullable<LineLayerSpecification['paint']>>({
    'line-color': outlineColor,
    'line-width': [
      'interpolate',
      ['linear'],
      ['zoom'],
      4,
      ['*', FAR_STRENGTH, outlineWidth],
      6,
      outlineWidth,
    ],
    'line-opacity': outlineOpacity,
    'line-layer-opacity': [
      'interpolate',
      ['linear'],
      ['zoom'],
      4,
      FAR_STRENGTH * layerOpacity,
      6,
      layerOpacity,
    ],
    'line-dasharray': outlineDashArray,
  });
  const bandPaint = $derived<NonNullable<LineLayerSpecification['paint']>>({
    'line-color': bandColor,
    'line-layer-opacity': layerOpacity,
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
  });
</script>

<GeoJSONSource id="airspace" maxzoom={24} promoteId="id" {data}>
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
