import type { UpdraftClient, WeglideGlider } from '#lib/client/index.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { RadioId } from '#lib/protocol/generated/RadioId.js';

import { untrack } from 'svelte';

const REFRESH_INTERVAL_MILLISECONDS = 60_000;

type Inputs = {
  client: () => UpdraftClient;
  /** The radio ID of the open target, or `null` while Updraft must not ask WeGlide about it. */
  radioId: () => RadioId | null;
  /** The last known position of the open target, or `undefined` while it is not available. */
  position: () => LatLon | undefined;
};

/**
 * The flight of today and the pilot of the open target from WeGlide.
 *
 * It loads the data when the position is known, and again each minute. The data stays when WeGlide
 * does not answer anymore, because the pilot does not need to know this.
 *
 * Create the instance during component initialization.
 */
export class WeglideData {
  #glider = $state.raw<WeglideGlider | null>(null);
  #picture = $state.raw<{ path: string; url: string } | null>(null);
  #loading = $state(false);

  constructor({ client, radioId, position }: Inputs) {
    // The effect must not run again for each new position.
    let currentRadioId = $derived(radioId());
    let positionKnown = $derived(position() !== undefined);

    $effect.pre(() => {
      let id = currentRadioId;
      this.#glider = null;
      this.#picture = null;
      this.#loading = id !== null;
      if (!id || !positionKnown) return;

      let active = true;
      let load = async () => {
        // The shell logs a failure.
        let glider = await client()
          .loadWeglideGlider(id, position()!)
          .catch(() => null);
        if (!active) return;
        this.#loading = false;
        if (!glider) return;
        this.#glider = glider;

        let path = glider.pilot?.picture;
        if (!path || path === this.#picture?.path) return;
        let url = await client()
          .loadWeglidePicture(path)
          .catch(() => null);
        if (active && url) this.#picture = { path, url };
      };
      void untrack(load);
      let timer = setInterval(load, REFRESH_INTERVAL_MILLISECONDS);
      return () => {
        active = false;
        clearInterval(timer);
      };
    });
  }

  /** `null` while WeGlide has not returned the glider. */
  get glider(): WeglideGlider | null {
    return this.#glider;
  }

  /** The profile picture of the pilot as a data URL, or `null` while it is not available. */
  get picture(): string | null {
    let isCurrent = this.#picture?.path === this.#glider?.pilot?.picture;
    return isCurrent ? (this.#picture?.url ?? null) : null;
  }

  /** Whether the first answer about the open target is missing. */
  get loading(): boolean {
    return this.#loading;
  }
}
