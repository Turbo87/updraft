import type { Map } from 'maplibre-gl';
import type { MapPadding } from '#lib/map-padding.js';
import type { MapState } from '#lib/map-state.svelte.js';

import { LngLatBounds } from 'maplibre-gl';

import { BASEMAP_MIN_ZOOM } from '#lib/map/basemap-style.js';
import { fitBounds } from '#lib/map/fit-bounds.js';

/**
 * The smallest zoom in the task editor. An out-and-return task of 1000 km fits on a phone in
 * portrait. The base map has no tiles below `BASEMAP_MIN_ZOOM`, so its area is then empty.
 */
const MIN_ZOOM = 4;

/** The space between the outer task points and the edges of the visible map area, in CSS pixels. */
const MARGIN: MapPadding = { top: 48, right: 48, bottom: 48, left: 48 };

type Coordinates = [longitude: number, latitude: number];

/**
 * Lets the camera show a large task, and stops follow mode.
 *
 * The returned function restores the previous camera. The follow mode from before then returns with
 * `resumeFollow()`, also if the pilot dragged the map in the editor.
 */
export function releaseCamera(map: Map, mapState: MapState): () => void {
  mapState.suspendFollow();
  let resume = mapState.followSuspension?.resume ?? false;
  let camera = {
    center: map.getCenter(),
    zoom: map.getZoom(),
    bearing: map.getBearing(),
    pitch: map.getPitch(),
    padding: map.getPadding(),
  };
  map.setMinZoom(MIN_ZOOM);

  return () => {
    map.jumpTo(camera);
    map.setMinZoom(BASEMAP_MIN_ZOOM);
    if (mapState.followSuspension) mapState.followSuspension.resume = resume;
  };
}

/**
 * Animates the map to the complete route, and removes the tilt of the map.
 *
 * A route without two points has no size. The map then shows its point or `ownship` in the middle
 * at `zoom`. Without both, the map keeps its center.
 */
export function showRoute(
  map: Map,
  route: Coordinates[],
  { ownship, zoom, padding }: { ownship: Coordinates | null; zoom: number; padding: MapPadding },
) {
  // The fit to the route is exact only without tilt.
  map.setPitch(0);
  if (route.length >= 2) {
    let bounds = new LngLatBounds();
    for (let coordinates of route) bounds.extend(coordinates);
    fitBounds(map, bounds, { padding, margin: MARGIN });
    return;
  }
  let center = route[0] ?? ownship;
  map.easeTo({ ...(center && { center }), zoom, padding });
}
