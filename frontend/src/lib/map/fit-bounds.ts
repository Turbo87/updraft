import type { LngLatBounds, Map } from 'maplibre-gl';
import type { MapPadding } from '#lib/map-padding.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

/**
 * The largest zoom of a fit. It keeps the surroundings of a small area visible, and flying gliders
 * stay in view for some time.
 */
export const MAX_FIT_ZOOM = 12;

type Options = {
  /** The part of the map that a sheet covers, from `mapPadding()`. */
  padding: MapPadding;
  /** The space between the bounds and the edges of the visible map area, in CSS pixels. */
  margin: MapPadding;
  /**
   * The center for bounds that are too large for the minimum zoom. Without it, the map shows the
   * center of the bounds.
   */
  fallbackCenter?: LatLon | null;
};

/**
 * Animates the map so that the visible map area contains `bounds`.
 *
 * The map does not move when the visible map area has no space for the margins.
 */
export function fitBounds(
  map: Map,
  bounds: LngLatBounds,
  { padding, margin, fallbackCenter = null }: Options,
) {
  let camera = map.cameraForBounds(bounds, {
    bearing: map.getBearing(),
    maxZoom: MAX_FIT_ZOOM,
    absolutePadding: true,
    padding: {
      top: padding.top + margin.top,
      right: padding.right + margin.right,
      bottom: padding.bottom + margin.bottom,
      left: padding.left + margin.left,
    },
  });
  // Without space for the margins, no camera fits the bounds.
  if (camera?.zoom === undefined) return;

  let tooLarge = camera.zoom < map.getMinZoom();
  map.easeTo({
    center:
      tooLarge && fallbackCenter
        ? [fallbackCenter.longitudeDegrees, fallbackCenter.latitudeDegrees]
        : camera.center,
    zoom: camera.zoom,
    // The padding does not contain the margin, so uneven margins move the center.
    offset: [(margin.left - margin.right) / 2, (margin.top - margin.bottom) / 2],
    padding,
  });
}
