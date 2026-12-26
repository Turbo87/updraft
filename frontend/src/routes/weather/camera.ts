import type { Map } from 'maplibre-gl';
import type { MapState } from '#lib/map-state.svelte.js';

/** The zoom of the map when the weather view opens. */
const START_ZOOM = 6;

/**
 * Zooms out around the ownship for the weather view.
 *
 * The returned function restores the previous camera and follow mode.
 */
export function zoomOut(map: Map, mapState: MapState): () => void {
  // The map inspector can have suspended follow mode before the Main Menu opened.
  mapState.resumeFollow();
  let { followMode } = mapState;
  let camera = {
    center: map.getCenter(),
    zoom: map.getZoom(),
    bearing: map.getBearing(),
    pitch: map.getPitch(),
  };
  mapState.followMode = true;
  map.jumpTo({ zoom: START_ZOOM });

  return () => {
    map.jumpTo(camera);
    mapState.followMode = followMode;
  };
}
