import type { Map } from 'maplibre-gl';
import type { MapState } from '#lib/map-state.svelte.js';

/** The smallest zoom of the weather view, which is also its zoom when it opens. */
const MIN_ZOOM = 6;

/**
 * Shows the region around the ownship for the weather view, without a tilt of the map.
 *
 * The returned function restores the previous camera and follow mode.
 */
export function showRegion(map: Map, mapState: MapState): () => void {
  // The map inspector can have suspended follow mode before the Main Menu opened.
  mapState.resumeFollow();
  let { followMode } = mapState;
  let camera = {
    center: map.getCenter(),
    zoom: map.getZoom(),
    bearing: map.getBearing(),
    pitch: map.getPitch(),
  };
  let minZoom = map.getMinZoom();
  let maxPitch = map.getMaxPitch();
  mapState.followMode = true;
  map.setMinZoom(MIN_ZOOM);
  // A tilted map shows a much larger area, which needs too many tiles.
  map.setMaxPitch(0);
  map.jumpTo({ zoom: MIN_ZOOM });

  return () => {
    // The previous zoom can be below the limit of the weather view.
    map.setMinZoom(minZoom);
    map.setMaxPitch(maxPitch);
    map.jumpTo(camera);
    mapState.followMode = followMode;
  };
}
