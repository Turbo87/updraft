import type { Map } from 'maplibre-gl';
import type { MapPadding } from '#lib/map-padding.js';
import type { MapState } from '#lib/map-state.svelte.js';

import { LngLatBounds } from 'maplibre-gl';

import { fitBounds } from '#lib/map/fit-bounds.js';

/**
 * The smallest zoom in the task editor. An out-and-return task of 1000 km fits on a phone in
 * portrait.
 */
const MIN_ZOOM = 4;

/**
 * The space between the outer task points and the edges of the visible map area, in CSS pixels. The
 * name of a point is usually below its circle.
 */
const MARGIN: MapPadding = { top: 48, right: 48, bottom: 72, left: 48 };

type Coordinates = [longitude: number, latitude: number];

/**
 * Lets the camera show a large task, removes the tilt of the map, and stops follow mode.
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
  let minZoom = map.getMinZoom();
  map.setMinZoom(MIN_ZOOM);
  let maxPitch = map.getMaxPitch();
  // The fit to the route and the distances of a tap are exact only without tilt.
  map.setMaxPitch(0);

  return () => {
    map.setMaxPitch(maxPitch);
    map.jumpTo(camera);
    map.setMinZoom(minZoom);
    if (mapState.followSuspension) mapState.followSuspension.resume = resume;
  };
}

/**
 * Animates the map to the complete route.
 *
 * A route without two points has no size. The map then shows its point or `ownship` in the middle
 * at `zoom`. Without both, the map keeps its center.
 */
export function showRoute(
  map: Map,
  route: Coordinates[],
  { ownship, zoom, padding }: { ownship: Coordinates | null; zoom: number; padding: MapPadding },
) {
  if (route.length >= 2) {
    let bounds = new LngLatBounds();
    for (let coordinates of route) bounds.extend(coordinates);
    fitBounds(map, bounds, { padding, margin: MARGIN });
    return;
  }
  let center = route[0] ?? ownship;
  map.easeTo({ ...(center && { center }), zoom, padding });
}
