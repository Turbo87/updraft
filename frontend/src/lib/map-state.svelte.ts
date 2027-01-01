import type { Map, MapMouseEvent } from 'maplibre-gl';
import type { AirspaceFeature } from '#lib/airspace.js';
import type { WeatherImage, WeatherLayer, WeglideFlight } from '#lib/client/index.js';
import type { FlightTrack } from '#lib/map/flight-track.svelte.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';

import { SvelteSet } from 'svelte/reactivity';

/** Holds the shared MapLibre map instance and camera state for one application session. */
export class MapState {
  map = $state.raw<Map | undefined>(undefined);
  waypointSourceStatus: 'loading' | 'ready' | 'failed' = $state('loading');
  /** The airspace that the map highlights, or `undefined` without a selection. */
  selectedAirspace = $state.raw<AirspaceFeature | undefined>(undefined);
  /**
   * The traffic target whose details are open, or `undefined` without one. It keeps its last values
   * after it leaves the traffic.
   */
  selectedTraffic = $state.raw<PublishedTrafficTarget | undefined>(undefined);
  /** The flight track of the selected traffic target, or `undefined` while it is not available. */
  flightTrack = $state.raw<FlightTrack | undefined>(undefined);
  /** The flight of today of the selected traffic target, or `undefined` while it is not known. */
  weglideFlight = $state.raw<WeglideFlight | undefined>(undefined);
  /**
   * Whether the map shows the whole flight track without the other traffic. Otherwise, it shows the
   * selected traffic target and the ownship. It is only set while there is a flight track.
   */
  wholeFlight = $state(false);
  /**
   * Gets each tap on the map before the map inspector. It returns `true` when the tap must not select a
   * position. `null` without such a function.
   */
  tapHandler: ((event: MapMouseEvent) => boolean) | null = null;
  /** The ID of the AAT area whose details are open, or `null` without such an area. Its target has a ring. */
  selectedAreaId = $state<number | null>(null);
  /** Whether the map shows a dot in the middle of each leg of the task. A drag of it inserts a point. */
  showLegDots = $state(false);
  /** The ID of the task point whose details are open, or `null` without such a point. */
  selectedPointId = $state<number | null>(null);
  /** The ID of the task point that has a ring on the map, or `null` without such a point. */
  markedPointId = $state<number | null>(null);
  /**
   * The ID of the task point that is not inserted yet, or `null` without such a point. The map marks the
   * legs that it adds and the leg that it removes.
   */
  previewedPointId = $state<number | null>(null);
  /**
   * The image of each layer in the weather view, or `null` for a hidden layer or a layer without an
   * image.
   *
   * It is `undefined` while the view is closed. The map then shows the flight data.
   */
  weatherImages = $state.raw<Record<WeatherLayer, WeatherImage | null> | undefined>(undefined);
  /** Whether the weather view shows each layer. The selection of the pilot stays until Updraft stops. */
  weatherLayers = $state<Record<WeatherLayer, boolean>>({ satellite: true, rain: true });
  /** The controls of the weather view. The labels of the distance circles stay beside them. */
  weatherControls = new SvelteSet<Element>();
  center = $state({ lat: 50.823, lng: 6.186 });
  zoom = $state(11);
  bearing = $state(0);
  pitch = $state(0);
  followMode = $state(true);
  /**
   * The suspension of follow mode, or `null` when follow mode is not suspended.
   *
   * `resume` tells whether follow mode turns on when the suspension ends.
   * A user drag during the suspension sets it to `false`, and `startFollow()` sets it to `true`.
   */
  followSuspension = $state<{ resume: boolean } | null>(null);

  /**
   * The zoom that the next return to the ownship animates to, or `null` to
   * keep the current zoom.
   */
  returnZoom: number | null = null;

  /** Follows the ownship of another mode. During a suspension, this waits for `resumeFollow()`. */
  startFollow() {
    this.returnZoom = null;
    if (this.followSuspension) this.followSuspension.resume = true;
    else this.followMode = true;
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
   * Ends the suspension and turns follow mode on if `resume` is set. Does
   * nothing without a suspension.
   */
  resumeFollow() {
    if (!this.followSuspension) return;
    this.followMode = this.followSuspension.resume;
    if (!this.followMode) this.returnZoom = null;
    this.followSuspension = null;
  }
}
