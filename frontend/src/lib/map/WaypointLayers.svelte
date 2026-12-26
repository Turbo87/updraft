<script lang="ts">
  import type { Position } from 'geojson';
  import type { ExpressionSpecification, SymbolLayerSpecification } from 'maplibre-gl';
  import type { AltitudeUnit } from '#lib/units.js';

  import { SymbolLayer } from 'svelte-maplibre-gl';

  import { convertAltitude } from '#lib/units.js';
  import { waypointSymbols } from '#lib/waypoint-symbols.js';
  import {
    LANDABLE_WAYPOINT_KINDS,
    MIN_ZOOM_OF_OTHER_WAYPOINTS,
    WAYPOINT_KIND,
  } from '#lib/waypoints.js';
  import { FONT_REGULAR } from './basemap-style';
  import {
    COLOR_AMBER_500,
    COLOR_GREEN_700,
    COLOR_RED_700,
    COLOR_SLATE_700,
    COLOR_VIOLET_700,
  } from './colors.generated';

  type Props = {
    id?: string;
    filter?: ExpressionSpecification | boolean;
    showLandables?: boolean;
    arrivalUnit?: AltitudeUnit;
    /** The places, as longitude and latitude, whose waypoints have no label. */
    unlabeledPlaces?: Position[];
  };

  let {
    id = 'waypoint',
    filter = true,
    showLandables = true,
    arrivalUnit,
    unlabeledPlaces = [],
  }: Props = $props();

  const LABEL_SIZE = 12;
  const LABEL_PADDING = 8;
  /**
   * The largest distance in meters between a waypoint and its place in `unlabeledPlaces`. At zoom 8,
   * where the labels start, MapLibre rounds the positions of a source to about 20 meters.
   */
  const SAME_PLACE_DISTANCE = 50;
  const iconImage: ExpressionSpecification = [
    'match',
    ['get', 'kind'],
    WAYPOINT_KIND.UNKNOWN,
    'updraft-sdf:unknown',
    ...waypointSymbols.slice(1).flatMap(({ sprite }, kind) => [kind + 1, `updraft-sdf:${sprite}`]),
    'updraft-sdf:unknown',
  ];
  const selected: ExpressionSpecification = $derived([
    'all',
    filter,
    showLandables ? true : ['!', ['in', ['get', 'kind'], ['literal', LANDABLE_WAYPOINT_KINDS]]],
  ]);
  const labeled: ExpressionSpecification = $derived(
    unlabeledPlaces.length === 0
      ? selected
      : [
          'all',
          selected,
          [
            '>',
            ['distance', { type: 'MultiPoint', coordinates: unlabeledPlaces }],
            SAME_PLACE_DISTANCE,
          ],
        ],
  );
  const visible: ExpressionSpecification = $derived([
    'all',
    selected,
    [
      'any',
      ['in', ['get', 'kind'], ['literal', LANDABLE_WAYPOINT_KINDS]],
      ['>=', ['zoom'], MIN_ZOOM_OF_OTHER_WAYPOINTS],
    ],
  ]);
  const layout: NonNullable<SymbolLayerSpecification['layout']> = {
    'icon-image': iconImage,
    'icon-size': scaledWaypointSize(0.5),
    'icon-allow-overlap': true,
    'icon-ignore-placement': true,
  };
  const color: ExpressionSpecification = $derived(
    arrivalUnit
      ? [
          'match',
          ['get', 'arrivalStatus'],
          'reachable',
          COLOR_GREEN_700,
          'belowReserve',
          COLOR_AMBER_500,
          'unreachable',
          COLOR_RED_700,
          COLOR_VIOLET_700,
        ]
      : ['match', ['get', 'kind'], LANDABLE_WAYPOINT_KINDS, COLOR_VIOLET_700, COLOR_SLATE_700],
  );
  const label: ExpressionSpecification = $derived(
    arrivalUnit
      ? [
          'case',
          ['has', 'arrivalMarginMeters'],
          [
            'let',
            'height',
            ['round', ['*', ['get', 'arrivalMarginMeters'], convertAltitude(1, arrivalUnit)]],
            [
              'concat',
              ['get', 'name'],
              '\n',
              ['case', ['boolean', ['get', 'arrivalStale'], false], '(', ''],
              ['case', ['>=', ['var', 'height'], 0], '+', ''],
              ['to-string', ['var', 'height']],
              arrivalUnit,
              ['case', ['boolean', ['get', 'arrivalStale'], false], ')', ''],
            ],
          ],
          ['get', 'name'],
        ]
      : ['get', 'name'],
  );
  const paint: NonNullable<SymbolLayerSpecification['paint']> = $derived({
    'icon-color': color,
    'icon-halo-color': '#ffffff',
    'icon-halo-width': scaledWaypointSize(1.5),
  });

  function scaledWaypointSize(size: number): ExpressionSpecification {
    return [
      'interpolate',
      ['linear'],
      ['zoom'],
      6,
      ['match', ['get', 'kind'], LANDABLE_WAYPOINT_KINDS, size * 0.5, size * 0.3],
      8,
      ['match', ['get', 'kind'], LANDABLE_WAYPOINT_KINDS, size, size * 0.8],
    ];
  }
</script>

<SymbolLayer id={`${id}-symbols`} filter={visible} beforeId="traffic-fixed" {layout} {paint} />
<SymbolLayer
  id={`${id}-runways`}
  beforeId="traffic-fixed"
  filter={[
    'all',
    selected,
    ['in', ['get', 'kind'], ['literal', LANDABLE_WAYPOINT_KINDS]],
    ['has', 'runwayDirection'],
  ]}
  layout={{
    'icon-image': 'updraft-sdf:runway',
    'icon-size': ['interpolate', ['linear'], ['zoom'], 6, 0.152, 8, 0.304],
    'icon-rotate': ['get', 'runwayDirection'],
    'icon-rotation-alignment': 'map',
    'icon-allow-overlap': true,
    'icon-ignore-placement': true,
  }}
  paint={{
    'icon-color': '#ffffff',
    'icon-halo-color': color,
    'icon-halo-width': ['interpolate', ['linear'], ['zoom'], 6, 0.25, 8, 0.5],
  }}
/>
<SymbolLayer
  id={`${id}-labels`}
  filter={labeled}
  beforeId="traffic-fixed"
  minzoom={8}
  layout={{
    'text-field': label,
    'text-font': FONT_REGULAR,
    'text-size': LABEL_SIZE,
    'text-padding': LABEL_PADDING,
    // Changing text must render before collision placement runs.
    ...(arrivalUnit
      ? { 'text-allow-overlap': true, 'text-anchor': 'top' }
      : { 'text-variable-anchor': ['top', 'bottom'] }),
    // Fixed anchors do not include collision padding in the label position.
    'text-radial-offset': 0.5 + (arrivalUnit ? LABEL_PADDING / LABEL_SIZE : 0),
    'symbol-sort-key': ['match', ['get', 'kind'], LANDABLE_WAYPOINT_KINDS, 0, 1],
  }}
  paint={{ 'text-color': COLOR_SLATE_700, 'text-halo-color': '#ffffff', 'text-halo-width': 1.5 }}
/>
