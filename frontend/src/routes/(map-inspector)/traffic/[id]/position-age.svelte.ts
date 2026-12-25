import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficStore } from '#lib/stores/traffic.svelte.js';

const OLD_AFTER_SECONDS = 60;

type Inputs = {
  /** The store that the target comes from. */
  traffic: () => TrafficStore;
  /** The target with its last values, or `undefined` while it is not available. */
  target: () => PublishedTrafficTarget | undefined;
};

/**
 * The age of the position of a traffic target on the clock of the store. It refreshes each second,
 * also after the target leaves the traffic.
 *
 * Create the instance during component initialization.
 */
export class PositionAge {
  /** The time of `TrafficStore.now()`, which is not reactive, at the last refresh of the age. */
  #now = $state(0);
  #inputs: Inputs;

  constructor(inputs: Inputs) {
    this.#inputs = inputs;

    $effect.pre(() => {
      let traffic = inputs.traffic();
      void inputs.target();
      this.#now = traffic.now();
      let clock = setInterval(() => (this.#now = traffic.now()), 1000);
      return () => clearInterval(clock);
    });
  }

  /** The age in seconds, or `null` without a target and for a target from before a seek. */
  get seconds(): number | null {
    let target = this.#inputs.target();
    return target ? this.#inputs.traffic().positionAgeSeconds(target, this.#now) : null;
  }

  /**
   * Whether the position is at least 60 seconds old. The core does not mark a target that left the
   * traffic as old, so this uses the age.
   */
  get old(): boolean {
    return (this.seconds ?? 0) >= OLD_AFTER_SECONDS;
  }
}
