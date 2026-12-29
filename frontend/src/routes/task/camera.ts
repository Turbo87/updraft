import type { Map } from 'maplibre-gl';
import type { MapPadding } from '#lib/map-padding.js';
import type { MapState } from '#lib/map-state.svelte.js';

import { LngLat, LngLatBounds } from 'maplibre-gl';

import { fitBounds } from '#lib/map/fit-bounds.js';

/**
 * The space between the outer task points and the edges of the visible map area, in CSS pixels. The
 * name of a point is usually below its circle.
 */
const MARGIN: MapPadding = { top: 48, right: 48, bottom: 72, left: 48 };

/**
 * The radius of the area that `showZone()` shows, as a multiple of the reach of the zone. The usual sizes
 * of a zone go up by a factor of 2 at most.
 */
const ZONE_SCALE = 2.1;

type Coordinates = [longitude: number, latitude: number];

/**
 * Removes the tilt of the map and stops follow mode, so that the camera can show the task.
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
    // No sheet covers the map after the editor. The padding of a control sheet can still animate away here.
    padding: { top: 0, right: 0, bottom: 0, left: 0 },
  };
  let maxPitch = map.getMaxPitch();
  // The fit to the route and the distances of a tap are exact only without tilt.
  map.setMaxPitch(0);

  return () => {
    map.setMaxPitch(maxPitch);
    map.jumpTo(camera);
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

/**
 * Animates the map to a task point and its zone. `reach` is the distance from the point to the outer edge
 * of the zone in meters. The map also shows an area around the zone, so that the zone can grow by one
 * usual step without another move of the map.
 */
export function showZone(
  map: Map,
  center: Coordinates,
  { reach, padding }: { reach: number; padding: MapPadding },
) {
  let bounds = LngLatBounds.fromLngLat(LngLat.convert(center), ZONE_SCALE * reach);
  fitBounds(map, bounds, { padding, margin: { top: 0, right: 0, bottom: 0, left: 0 } });
}

/**
 * Tells whether a zone with this reach needs another call of `showZone()`, because it does not fit into
 * the area of the last call or is very small in it.
 */
export function needsOtherZoom(reach: number, shownReach: number): boolean {
  return reach > ZONE_SCALE * shownReach || reach < shownReach / 3;
}
