import type { PositionInspection, UpdraftClient } from '#lib/client/index.js';
import type { Instruments } from '#lib/protocol/generated/Instruments.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { untrack } from 'svelte';

const NO_VALUES: PositionInspection = { terrainElevationMeters: null, glide: null };

type Inputs = {
  client: UpdraftClient;
  /** The selected position, or `null` for invalid route coordinates. */
  position: () => LatLon | null;
  instruments: () => Instruments;
};

/**
 * Inspects the terrain and the glide at the selected position.
 *
 * The glide values depend on the ownship, so a change of the GPS position or
 * the fused altitude sends a new request. Only one request runs at a time.
 * Changes during a request send one more request after it. Create the
 * inspector during component initialization.
 */
export class PositionInspector {
  #current = $state.raw<PositionInspection>();

  constructor(inputs: Inputs) {
    let ownship = $derived.by(() => {
      let { gps, derived } = inputs.instruments();
      return JSON.stringify([gps?.position, gps?.stale, derived?.altitude]);
    });

    $effect(() => {
      let position = inputs.position();
      untrack(() => (this.#current = undefined));
      if (!position) return;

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
          try {
            let inspection = await inputs.client.inspectPosition(position);
            if (active) this.#current = inspection;
          } catch (error) {
            if (!active) return;
            console.warn('Failed to inspect the selected position', error);
            this.#current ??= NO_VALUES;
          }
        } while (active && pending);
        running = false;
      };

      $effect(() => {
        void ownship;
        void untrack(request);
      });

      return () => {
        active = false;
      };
    });
  }

  /** The values at the selected position, or `undefined` before the first response. */
  get current(): PositionInspection | undefined {
    return this.#current;
  }
}
