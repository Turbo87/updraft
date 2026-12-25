import type { UpdraftClient } from '#lib/client/index.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficStore } from '#lib/stores/traffic.svelte.js';

import { untrack } from 'svelte';

const REQUEST_INTERVAL_MILLISECONDS = 10_000;

type Inputs = {
  client: () => UpdraftClient;
  /** The store that the target comes from. */
  traffic: () => TrafficStore;
  /** The target with its last values, or `undefined` while it is not available. */
  target: () => PublishedTrafficTarget | undefined;
};

/**
 * The elevation of the terrain below a traffic target.
 *
 * It asks the client again at most every 10 seconds, so the elevation can belong to an earlier
 * position. The last position of a silent target also gets its elevation, but not the position of a
 * target from before a seek. The interval uses the clock of the store, because a target in a fast
 * replay flies far in 10 real seconds.
 *
 * Create the instance during component initialization.
 */
export class TerrainElevation {
  #meters = $state<number | null>(null);

  constructor(inputs: Inputs) {
    let active = true;
    let running = false;
    let requested: { position: LatLon; at: number } | undefined;

    let request = async () => {
      let target = inputs.target();
      let traffic = inputs.traffic();
      // A request for the old position would delay the request for the next report.
      if (!target || traffic.isFromBeforeSeek(target)) return;
      let { position } = target;
      let now = traffic.now();
      if (running || position === requested?.position) return;
      // A seek in a replay can set an earlier clock.
      if (requested && Math.abs(now - requested.at) < REQUEST_INTERVAL_MILLISECONDS) return;

      requested = { position, at: now };
      running = true;
      try {
        let { terrainElevationMeters } = await inputs.client().inspectPosition(position);
        this.#meters = terrainElevationMeters;
      } catch (error) {
        if (!active) return;
        console.warn('Failed to find the terrain below traffic', error);
        this.#meters = null;
      } finally {
        running = false;
      }
    };

    $effect(() => {
      void inputs.target();
      void untrack(request);
      let clock = setInterval(request, 1000);
      return () => clearInterval(clock);
    });
    $effect(() => () => (active = false));
  }

  /** The elevation in meters MSL, or `null` while it is not known and without terrain data. */
  get meters(): number | null {
    return this.#meters;
  }
}
