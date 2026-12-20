import type { Map } from 'maplibre-gl';
import type { AirspaceFeature } from '#lib/airspace.js';
import type { SatelliteStatus } from '#lib/client/index.js';

/** Holds the shared MapLibre map instance and camera state for one application session. */
export class MapState {
  map = $state.raw<Map | undefined>(undefined);
  waypointSourceStatus: 'loading' | 'ready' | 'failed' = $state('loading');
  /** The airspace that the map highlights, or `undefined` without a selection. */
  selectedAirspace = $state.raw<AirspaceFeature | undefined>(undefined);
  /**
   * The satellite image of the weather view, or `null` while the view has no image.
   *
   * It is `undefined` while the view is closed. The map then shows the flight data.
   */
  satelliteImage = $state.raw<SatelliteStatus['image'] | undefined>(undefined);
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
   * The zoom that the next return to the ownship animates to, or `null` to
   * keep the current zoom.
   */
  returnZoom: number | null = null;

  /** Follows the ownship of another mode. This ends a suspension without its effect. */
  startFollow() {
    this.returnZoom = null;
    this.followSuspension = null;
    this.followMode = true;
  }

  /**
   * Turns follow mode off until `resumeFollow()`.
   *
   * Only the first call of a suspension records whether follow mode was on.
   */
  suspendFollow() {
    this.returnZoom = null;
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
    if (!this.followMode) this.returnZoom = null;
    this.followSuspension = null;
  }
}
