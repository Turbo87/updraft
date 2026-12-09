import type { Map } from 'maplibre-gl';

/** Holds the shared MapLibre map instance and camera state for one application session. */
export class MapState {
  map = $state.raw<Map | undefined>(undefined);
  waypointSourceStatus: 'loading' | 'ready' | 'failed' = $state('loading');
  center = $state({ lat: 50.823, lng: 6.186 });
  zoom = $state(11);
  bearing = $state(0);
  pitch = $state(0);
  followMode = $state(true);
  /**
   * The suspension of follow mode, or `null` when follow mode is not suspended.
   *
   * `resume` tells whether follow mode turns on again when the suspension ends.
   * A user drag during the suspension sets it to `false`.
   */
  followSuspension = $state<{ resume: boolean } | null>(null);

  /**
   * Turns follow mode off until `resumeFollow()`.
   *
   * Only the first call of a suspension records whether follow mode was on.
   */
  suspendFollow() {
    this.followSuspension ??= { resume: this.followMode };
    this.followMode = false;
  }

  /**
   * Ends the suspension and turns follow mode on again if it was on before
   * and the user did not drag the map. Does nothing without a suspension.
   */
  resumeFollow() {
    if (!this.followSuspension) return;
    this.followMode = this.followSuspension.resume;
    this.followSuspension = null;
  }
}
