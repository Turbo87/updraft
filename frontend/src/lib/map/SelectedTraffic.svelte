<!--
@component
Marks one traffic target with a ring, and links it to the ownship with a dashed line that shows the
distance and the true bearing.

The label is in the middle of the line. It moves above the target when the line is too short for it
or when a sheet or the edge of the map hides the middle.
-->

<script lang="ts">
  import type * as GeoJSON from 'geojson';
  import type { ExpressionSpecification, LngLatLike, Map as MapLibreMap } from 'maplibre-gl';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';

  import {
    CircleLayer,
    GeoJSONSource,
    getMapContext,
    LineLayer,
    SymbolLayer,
  } from 'svelte-maplibre-gl';

  import { calculateDistanceAndBearing, closestLongitude } from '#lib/geographic-position.js';
  import { formatDistance } from '#lib/units.js';
  import { FONT_BOLD } from './basemap-style';
  import { COLOR_FUCHSIA_600, COLOR_FUCHSIA_700, COLOR_WHITE } from './colors.generated';
  import { positionCoordinates } from './ownship';

  /** The label and the two symbols need this length of the line, in CSS pixels. */
  const MIN_LABELED_PIXELS = 150;
  /** Half of the space that the longest label needs, in CSS pixels. */
  const HALF_LABEL = { width: 55, height: 12 };

  type Props = {
    /** The position of the target, or `undefined` without a marked target. */
    target: LatLon | undefined;
    /** The received position. Without it, the target has no line and no label. */
    ownship: LatLon | null;
    distanceUnit: DistanceUnit;
  };

  let { target, ownship, distanceUnit }: Props = $props();

  const { map } = getMapContext();
  let labelOnLine = $state(false);

  const link = $derived.by(() => {
    if (!target || !ownship) return null;
    let from = positionCoordinates(ownship);
    let longitude = closestLongitude(target.longitudeDegrees, ownship.longitudeDegrees);
    let to: [number, number] = [longitude, target.latitudeDegrees];

    let { distanceMeters, bearingDegrees } = calculateDistanceAndBearing(ownship, target);
    let bearing = String(Math.round(bearingDegrees) % 360).padStart(3, '0');
    let text = `${formatDistance(distanceMeters, distanceUnit)} ${distanceUnit}  ${bearing}°`;
    return { from, to, text };
  });

  /** The layers stay on the map without a target, so that their order never changes. */
  const data = $derived.by((): GeoJSON.FeatureCollection => {
    let features: GeoJSON.Feature[] = [];
    if (target) {
      let coordinates = positionCoordinates(target);
      features.push(feature('target', { type: 'Point', coordinates }));
    }
    if (link) {
      let { from, to, text } = link;
      let middle = [(from[0] + to[0]) / 2, (from[1] + to[1]) / 2];
      let coordinates = labelOnLine ? middle : to;
      features.push(
        feature('line', { type: 'LineString', coordinates: [from, to] }),
        feature('label', { type: 'Point', coordinates }, { text, onLine: labelOnLine }),
      );
    }
    return { type: 'FeatureCollection', features };
  });

  $effect(() => {
    if (!map || !link) return;
    let { from, to } = link;
    let update = () => (labelOnLine = fitsLabel(map, from, to));
    update();
    map.on('move', update);
    return () => map.off('move', update);
  });

  /** Tells whether a line has space for the label at its middle, and whether the middle is visible. */
  function fitsLabel(map: MapLibreMap, from: LngLatLike, to: LngLatLike): boolean {
    let start = map.project(from);
    let end = map.project(to);
    if (start.dist(end) < MIN_LABELED_PIXELS) return false;

    let { x, y } = start.add(end).div(2);
    let { clientWidth, clientHeight } = map.getCanvas();
    let { top = 0, right = 0, bottom = 0, left = 0 } = map.getPadding();
    let { width, height } = HALF_LABEL;
    return (
      x > left + width &&
      x < clientWidth - right - width &&
      y > top + height &&
      y < clientHeight - bottom - height
    );
  }

  type Kind = 'target' | 'line' | 'label';

  function feature(kind: Kind, geometry: GeoJSON.Geometry, properties = {}): GeoJSON.Feature {
    return { type: 'Feature', properties: { kind, ...properties }, geometry };
  }

  function ofKind(kind: Kind): ExpressionSpecification {
    return ['==', ['get', 'kind'], kind];
  }
</script>

<GeoJSONSource id="selected-traffic" maxzoom={24} {data}>
  <LineLayer
    id="selected-traffic-line-halo"
    beforeId="traffic-trail"
    filter={ofKind('line')}
    paint={{ 'line-color': COLOR_WHITE, 'line-width': 5, 'line-opacity': 0.8 }}
  />
  <LineLayer
    id="selected-traffic-line"
    beforeId="traffic-trail"
    filter={ofKind('line')}
    paint={{ 'line-color': COLOR_FUCHSIA_600, 'line-width': 2, 'line-dasharray': [3, 2] }}
  />
  <!-- The ring grows with the traffic symbols. It is also larger than a symbol with a warning. -->
  <CircleLayer
    id="selected-traffic-ring-halo"
    beforeId="traffic-hit"
    filter={ofKind('target')}
    paint={{
      'circle-radius': ['interpolate', ['linear'], ['zoom'], 6, 10, 10, 20],
      'circle-color': COLOR_FUCHSIA_600,
      'circle-opacity': 0.12,
      'circle-stroke-color': COLOR_WHITE,
      'circle-stroke-width': 5,
    }}
  />
  <CircleLayer
    id="selected-traffic-ring"
    beforeId="traffic-hit"
    filter={ofKind('target')}
    paint={{
      'circle-radius': ['interpolate', ['linear'], ['zoom'], 6, 11, 10, 21],
      'circle-opacity': 0,
      'circle-stroke-color': COLOR_FUCHSIA_600,
      'circle-stroke-width': 3,
    }}
  />
  <SymbolLayer
    id="selected-traffic-label"
    filter={ofKind('label')}
    layout={{
      'text-field': ['get', 'text'],
      'text-font': FONT_BOLD,
      'text-size': 15,
      'text-max-width': 100,
      // Changing text must render before collision placement runs.
      'text-allow-overlap': true,
      // The label of the traffic symbol is below the target.
      'text-anchor': ['case', ['get', 'onLine'], 'center', 'bottom'],
      'text-offset': ['case', ['get', 'onLine'], ['literal', [0, 0]], ['literal', [0, -1.8]]],
    }}
    paint={{
      'text-color': COLOR_FUCHSIA_700,
      'text-halo-color': COLOR_WHITE,
      'text-halo-width': 2.5,
    }}
  />
</GeoJSONSource>
