import type { ReceivedAltitude, TrafficTrails } from '#lib/map/traffic-trail.js';

import { HISTORY_MILLISECONDS } from '#lib/map/traffic-trail.js';

/**
 * The altitudes of the open target in the 10 minutes before its last position.
 *
 * `TrafficTrails` removes the altitudes of a target that leaves the traffic. This keeps them, and
 * continues them when the target returns.
 */
export class TargetAltitudes {
  #trails: TrafficTrails | undefined;

  /** The altitudes with the oldest first. */
  current = $state.raw<readonly ReceivedAltitude[]>([]);

  /**
   * The oldest known altitude when the details opened, or the first one after that. It stays when it
   * is older than 10 minutes, so that the data from WeGlide does not fill a later gap.
   */
  first = $state.raw<ReceivedAltitude>();

  /**
   * Adds the new altitudes of the target. Call it after each update of the traffic.
   *
   * Other `trails` than before mean a seek or another mode, so the earlier altitudes are removed.
   */
  update(trails: TrafficTrails, id: string): void {
    if (trails !== this.#trails) {
      this.current = [];
      this.first = undefined;
    }
    this.#trails = trails;

    let latest = trails.altitudes(id);
    let last = latest.at(-1)?.milliseconds;
    if (last === undefined || last === this.current.at(-1)?.milliseconds) return;
    this.first ??= latest[0];
    let start = last - HISTORY_MILLISECONDS;
    let earlier = this.current.filter(
      ({ milliseconds }) => milliseconds >= start && milliseconds < latest[0]!.milliseconds,
    );
    this.current = [...earlier, ...latest];
  }
}
