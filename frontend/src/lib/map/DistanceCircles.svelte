<!--
@component
The distance circles around the ownship symbol, with a label at the top of each circle.

The circles follow the symbol in steps of `MIN_SHIFT`, because MapLibre loads all of them again after
each step.
-->

<script lang="ts">
  import type { FeatureCollection } from 'geojson';
  import type { Map as MapLibreMap } from 'maplibre-gl';
  import type { MapPadding } from '#lib/map-padding.js';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';
  import type { DistanceCircle } from './distance-circles';

  import { untrack } from 'svelte';
  import { Point } from 'maplibre-gl';
  import { GeoJSONSource, getMapContext, LineLayer, SymbolLayer } from 'svelte-maplibre-gl';

  import { FONT_BOLD } from './basemap-style';
  import { COLOR_SLATE_500, COLOR_WHITE } from './colors.generated';
  import { circleLabels, circleLines, distanceCircles } from './distance-circles';
  import { positionCoordinates } from './ownship';

  const NOTHING: FeatureCollection = { type: 'FeatureCollection', features: [] };
  /**
   * A shorter movement of the ownship on the screen is not visible, in CSS pixels. On a tilted map, the
   * near part of a circle moves farther than the ownship.
   */
  const MIN_SHIFT = 0.5;
  /** Half of the space that the longest label needs, in CSS pixels. */
  const HALF_LABEL = { width: 28, height: 14 };

  type Props = {
    /** The position of the ownship symbol, or `undefined` when the map shows no circles. */
    position: LatLon | undefined;
    unit: DistanceUnit;
    /** The layer above the lines, or `undefined` for the top of the map. */
    beforeId: string | undefined;
    /** The layer above the labels, or `undefined` for the top of the map. */
    labelsBeforeId?: string;
    /** Shows the lines with more contrast, so that they are visible above the weather images. */
    prominent?: boolean;
    /** Elements above the map that must not cover a label. */
    controls?: Iterable<Element>;
  };

  let {
    position,
    unit,
    beforeId,
    labelsBeforeId,
    prominent = false,
    controls = [],
  }: Props = $props();

  const { map } = getMapContext();
  // A label at the edge of the map moves during a pan, but the lines do not. Two sources prevent that
  // MapLibre loads the lines again for each new place of a label.
  let lines = $state.raw<FeatureCollection>(NOTHING);
  /** The latest circles, with the position of the ownship and the unit that they have. */
  let shown = $state.raw<{ center: LatLon; unit: DistanceUnit; circles: DistanceCircle[] }>();
  const labels = $derived(shown ? circleLabels(shown.circles, shown.unit) : NOTHING);
  /** The corners of the areas in `labelAreas()` at the last calculation, on the ground. */
  let areaCorners: [number, number][] = [];

  $effect(() => {
    void [position, unit, ...controls];
    untrack(update);
  });

  $effect(() => {
    map?.on('move', update);
    return () => map?.off('move', update);
  });

  function update() {
    if (!map || !position) {
      shown = undefined;
      lines = NOTHING;
      return;
    }

    let screenAreas = labelAreas(map);
    let center = position;
    if (shown?.unit === unit) {
      let shift = project(map, position).sub(project(map, shown.center));
      if (shift.mag() < MIN_SHIFT) {
        center = shown.center;
        // In follow mode, the areas move over the ground together with the ownship.
        let screenCorners = screenAreas.flat();
        let sameControls = areaCorners.length === screenCorners.length;
        let isUnmoved = (corner: [number, number], index: number) =>
          map.project(corner).add(shift).dist(screenCorners[index]) < MIN_SHIFT;
        if (sameControls && areaCorners.every(isUnmoved)) return;
      }
    }

    let { clientWidth, clientHeight } = map.getCanvas();
    let unproject = (points: Point[]) => points.map((point) => map.unproject(point).toArray());
    let [labelArea, ...covered] = screenAreas.map(unproject);
    areaCorners = [labelArea, ...covered].flat();
    let circles = distanceCircles(center, unit, {
      zoom: map.getZoom(),
      bearingDegrees: map.getBearing(),
      corners: unproject(rectangle(0, 0, clientWidth, clientHeight)),
      labelArea,
      covered,
    });

    let previous = center === shown?.center && unit === shown.unit ? shown.circles : null;
    if (JSON.stringify(circles) === JSON.stringify(previous)) return;
    let distances = circles.map(({ distance }) => distance);
    let sameLines = previous?.map(({ distance }) => distance).join() === distances.join();
    if (!sameLines) lines = circleLines(center, unit, distances);
    shown = { center, unit, circles };
  }

  function project(map: MapLibreMap, position: LatLon): Point {
    return map.project(positionCoordinates(position));
  }

  /**
   * Returns the corners of the area in which the center of a label can be, and then of the area around
   * each control in which it cannot be, on the screen.
   */
  function labelAreas(map: MapLibreMap): Point[][] {
    let { clientWidth, clientHeight } = map.getCanvas();
    let padding = map.getPadding();
    let style = getComputedStyle(map.getContainer());
    let covered = (edge: keyof MapPadding) => {
      let safeArea = parseFloat(style.getPropertyValue(`--safe-area-${edge}`)) || 0;
      return Math.max(padding[edge] ?? 0, safeArea);
    };
    let { width, height } = HALF_LABEL;
    let area = rectangle(
      covered('left') + width,
      covered('top') + height,
      clientWidth - covered('right') - width,
      clientHeight - covered('bottom') - height,
    );
    let origin = map.getContainer().getBoundingClientRect();
    let controlAreas = Array.from(controls, (control) => {
      let { left, top, right, bottom } = control.getBoundingClientRect();
      return rectangle(
        left - origin.left - width,
        top - origin.top - height,
        right - origin.left + width,
        bottom - origin.top + height,
      );
    });
    return [area, ...controlAreas];
  }

  /** Returns the corners of a rectangle, clockwise from the top left corner. */
  function rectangle(left: number, top: number, right: number, bottom: number): Point[] {
    return [
      new Point(left, top),
      new Point(right, top),
      new Point(right, bottom),
      new Point(left, bottom),
    ];
  }
</script>

<!-- The layers stay on the map without circles, so that their order never changes. -->
<GeoJSONSource id="distance-circles" maxzoom={24} data={lines}>
  <LineLayer
    id="distance-circles-halo"
    {beforeId}
    paint={{ 'line-color': COLOR_WHITE, 'line-width': 3, 'line-opacity': prominent ? 0.6 : 0.35 }}
  />
  <LineLayer
    id="distance-circles-line"
    {beforeId}
    paint={{
      'line-color': COLOR_SLATE_500,
      'line-width': 1,
      'line-opacity': prominent ? 0.8 : 0.45,
    }}
  />
</GeoJSONSource>

<GeoJSONSource id="distance-circle-labels" maxzoom={24} data={labels}>
  <SymbolLayer
    id="distance-circle-labels"
    beforeId={labelsBeforeId}
    layout={{
      'text-field': ['get', 'text'],
      'text-font': FONT_BOLD,
      'text-size': 12,
      // A label that waits for the collision placement blinks after each update.
      'text-allow-overlap': true,
    }}
    paint={{
      'text-color': COLOR_SLATE_500,
      'text-halo-color': COLOR_WHITE,
      'text-halo-width': 2.5,
    }}
  />
</GeoJSONSource>
