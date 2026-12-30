<!--
@component
The distance circles around the ownship symbol, with a label at the top of each circle.
-->

<script lang="ts">
  import type { Map as MapLibreMap } from 'maplibre-gl';
  import type { MapPadding } from '#lib/map-padding.js';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';
  import type { LabelSpace, ScreenArea } from './distance-circles';

  import { getMapContext } from 'svelte-maplibre-gl';

  import { getLocale } from '#lib/paraglide/runtime.js';
  import { mountCustomLayer } from './custom-layer';
  import {
    DistanceCircleLabelsLayer,
    DistanceCircleLinesLayer,
    DistanceCircleRings,
  } from './distance-circles-layer';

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
  const rings = new DistanceCircleRings();
  const lines = new DistanceCircleLinesLayer(rings);
  const labels = new DistanceCircleLabelsLayer(rings, labelSpace);

  $effect(() => {
    // The labels also depend on these values. The layer reads them while it draws.
    void [getLocale(), ...controls];
    rings.circles = position ? { position, unit, prominent } : null;
    map?.triggerRepaint();
  });

  mountCustomLayer(lines, () => beforeId);
  mountCustomLayer(labels, () => labelsBeforeId);

  /** Returns the visible part of the map without the controls, smaller by half a label on each side. */
  function labelSpace(map: MapLibreMap): LabelSpace {
    let { clientWidth, clientHeight } = map.getCanvas();
    let padding = map.getPadding();
    let style = getComputedStyle(map.getContainer());
    let hidden = (edge: keyof MapPadding) => {
      let safeArea = parseFloat(style.getPropertyValue(`--safe-area-${edge}`)) || 0;
      return Math.max(padding[edge] ?? 0, safeArea);
    };
    let { width, height } = HALF_LABEL;
    let area = {
      left: hidden('left') + width,
      top: hidden('top') + height,
      right: clientWidth - hidden('right') - width,
      bottom: clientHeight - hidden('bottom') - height,
    };
    let origin = map.getContainer().getBoundingClientRect();
    let covered = Array.from(controls, (control): ScreenArea => {
      let { left, top, right, bottom } = control.getBoundingClientRect();
      return {
        left: left - origin.left - width,
        top: top - origin.top - height,
        right: right - origin.left + width,
        bottom: bottom - origin.top + height,
      };
    });
    return { area, covered };
  }
</script>
