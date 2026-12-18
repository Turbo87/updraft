import type { ComponentProps } from 'svelte';
import type { MapState } from '#lib/map-state.svelte.js';
import type Map from './Map.svelte';

import { FakeClient } from '#lib/client/fake.js';
import { instrumentsFixture } from '#lib/instruments.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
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
    hillshadeDirection: 'fixed',
    instruments: instrumentsFixture(),
    mapState,
    traffic: new TrafficStore(),
    relativeAltitudeDistance: 10_000,
    trafficTrailMode: 'vario',
    trail: new TrailStore(new FakeClient()),
    trailColorMode: 'relativeVario',
    units: metricUnits,
    airspace: { generation: 0, sources: [] },
    testMode: true,
  } satisfies ComponentProps<typeof Map>;
}
