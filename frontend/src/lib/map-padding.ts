import type { Map } from 'maplibre-gl';

/** Space at the edges of the map container, in CSS pixels. */
export type MapPadding = Record<'top' | 'right' | 'bottom' | 'left', number>;

/**
 * Converts the screen area that a sheet covers to map padding, so that the
 * visible map area excludes the sheet.
 *
 * `covered` counts in CSS pixels from the bottom and the left edge of the
 * screen, but the padding counts from the edges of the map container.
 */
export function mapPadding(map: Map, covered: { bottom: number; left: number }): MapPadding {
  let container = map.getContainer().getBoundingClientRect();
  return {
    top: 0,
    right: 0,
    bottom: Math.max(0, covered.bottom - (window.innerHeight - container.bottom)),
    left: Math.max(0, covered.left - container.left),
  };
}

/** Sets the map padding without a visible camera move. */
export function setPaddingInPlace(map: Map, padding: MapPadding) {
  let { left, right, top, bottom } = padding;
  let canvas = map.getCanvas();
  map.jumpTo({
    center: map.unproject([
      (left + canvas.clientWidth - right) / 2,
      (top + canvas.clientHeight - bottom) / 2,
    ]),
    padding,
  });
}
