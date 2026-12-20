import type { Map } from 'maplibre-gl';
import type { MapViewport } from './client';

/** In follow mode the map moves with each frame, but the requests need only a rough area. */
const UPDATE_INTERVAL_MS = 1000;

/**
 * Reports the visible map now, and at most once per second while it changes.
 *
 * The returned function stops the reports.
 */
export function reportViewport(map: Map, report: (bounds: MapViewport) => void): () => void {
  let timer: ReturnType<typeof setTimeout> | undefined;

  function update() {
    timer = undefined;
    let bounds = map.getBounds();
    report([bounds.getWest(), bounds.getSouth(), bounds.getEast(), bounds.getNorth()]);
  }
  function scheduleUpdate() {
    timer ??= setTimeout(update, UPDATE_INTERVAL_MS);
  }

  update();
  map.on('move', scheduleUpdate);
  map.on('resize', scheduleUpdate);
  return () => {
    clearTimeout(timer);
    map.off('move', scheduleUpdate);
    map.off('resize', scheduleUpdate);
  };
}
