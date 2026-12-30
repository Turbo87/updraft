import type { Map as MapLibreMap } from 'maplibre-gl';
import type { ComponentProps } from 'svelte';
import type { MapState } from '#lib/map-state.svelte.js';
import type { DistanceCircleLabelsLayer, DistanceCircleLinesLayer } from './distance-circles-layer';
import type Map from './Map.svelte';

import { FakeClient } from '#lib/client/fake.js';
import { instrumentsFixture } from '#lib/instruments.fixture.js';
import { settingsFixture } from '#lib/settings.fixture.js';
import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { TrailStore } from '#lib/stores/trail.svelte.js';

/**
 * The longest time in milliseconds that a map test waits for the map to load or render.
 *
 * Browser test files run in parallel pages that share the CPU. Then a map can take
 * more than 2 seconds to load its style or render its features. The default
 * `vi.waitFor()` timeout of 1 second is too short for that.
 */
export const MAP_WAIT_TIMEOUT = 5_000;

export function mapProps(mapState: MapState) {
  return {
    instruments: instrumentsFixture(),
    mapState,
    traffic: new TrafficStore(),
    trail: new TrailStore(new FakeClient()),
    settings: settingsFixture(),
    airspace: { generation: 0, sources: [] },
    testMode: true,
  } satisfies ComponentProps<typeof Map>;
}

/** Returns a vector tile with one point in its center. The point is in the layer `test`. */
export function pointTile(id: number): ArrayBuffer {
  let bytes = Uint8Array.fromHex('1a180a0474657374120b08001801220509802080202880207802');
  bytes[11] = id;
  return bytes.buffer;
}

/** Returns the distance circles and their labels in the last frame of the map. */
export function drawnDistanceCircles(map: MapLibreMap) {
  type CustomLayer<T> = { implementation: T } | undefined;
  let lines = map.getLayer('distance-circles-line') as CustomLayer<DistanceCircleLinesLayer>;
  let labels = map.getLayer('distance-circle-labels') as CustomLayer<DistanceCircleLabelsLayer>;
  return {
    distances: lines?.implementation.drawn ?? [],
    labels: labels?.implementation.drawn ?? [],
  };
}
