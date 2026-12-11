import type { AirspaceDistance, UpdraftClient } from '#lib/client/index.js';
import type { Instruments } from '#lib/protocol/generated/Instruments.js';
import type { HorizontalDistance } from './airspace-relation';

import { untrack } from 'svelte';

type Inputs = {
  client: UpdraftClient;
  /** The GeoJSON ID of the airspace, or `null` for an invalid route ID. */
  id: () => string | null;
  instruments: () => Instruments;
};

/**
 * Measures the horizontal distance from the GPS position to an airspace.
 *
 * A change of the GPS position sends a new request. Only one request runs at
 * a time. Changes during a request send one more request after it. Create the
 * instance during component initialization.
 */
export class OwnshipDistance {
  #result = $state.raw<AirspaceDistance | null>(null);
  #instruments: () => Instruments;

  constructor(inputs: Inputs) {
    this.#instruments = inputs.instruments;
    let position = $derived(JSON.stringify(inputs.instruments().gps?.position ?? null));

    $effect(() => {
      let id = inputs.id();
      untrack(() => (this.#result = null));
      if (id === null) return;

      let active = true;
      let running = false;
      let pending = false;
      let request = async () => {
        if (running) {
          pending = true;
          return;
        }
        running = true;
        do {
          pending = false;
          let position = inputs.instruments().gps?.position;
          if (!position) {
            this.#result = null;
            break;
          }
          try {
            let result = await inputs.client.airspaceDistance(id, position);
            if (active) this.#result = result;
          } catch (error) {
            if (!active) return;
            console.warn('Failed to measure the airspace distance', error);
            this.#result = null;
          }
        } while (active && pending);
        running = false;
      };

      $effect(() => {
        void position;
        void untrack(request);
      });

      return () => {
        active = false;
      };
    });
  }

  /**
   * The distance, or `null` without a GPS position or a response.
   *
   * The distance is stale while the GPS position is stale.
   */
  get current(): HorizontalDistance | null {
    let gps = this.#instruments().gps;
    if (!gps || !this.#result) return null;
    let { inside, distanceMeters } = this.#result;
    return { meters: inside ? 0 : distanceMeters, stale: gps.stale };
  }
}
