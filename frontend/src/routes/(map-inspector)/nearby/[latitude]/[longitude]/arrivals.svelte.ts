import type { FeatureCollection } from 'geojson';
import type { MapViewport, UpdraftClient } from '#lib/client/index.js';
import type { WaypointFeature } from '#lib/waypoints.js';
import type { WaypointInspectionResult } from './inspection.svelte';

import { untrack } from 'svelte';

import { LANDABLE_WAYPOINT_KINDS } from '#lib/waypoints.js';

/**
 * The margin around the landable waypoints in the arrival box, in degrees.
 *
 * The backend normalizes the longitudes of the box. The rounding often excludes
 * a waypoint on the edge of a box without margin.
 */
const BOX_MARGIN_DEGREES = 0.01;

const NO_ARRIVALS: ReadonlyMap<string, WaypointArrival> = new Map();

/** The arrival at a landable waypoint, with the same values as the map label. */
export type WaypointArrival = {
  /** The arrival height above the waypoint after the reserve, in meters. */
  marginMeters: number;
  status: 'reachable' | 'belowReserve' | 'unreachable';
  stale: boolean;
};

type Inputs = {
  client: UpdraftClient;
  waypoints: () => WaypointInspectionResult;
  /** The waypoint catalog generation. Arrival updates of other generations are ignored. */
  generation: () => number;
};

/**
 * Subscribes to the arrivals of the inspected landable waypoints.
 *
 * The subscription covers only the inspected waypoints, so the arrivals stay
 * available when the user pans the map. Create it during component
 * initialization. The subscription closes with the component.
 */
export class InspectionArrivals {
  #arrivals = $state.raw(NO_ARRIVALS);

  constructor(inputs: Inputs) {
    $effect(() => {
      let waypoints = inputs.waypoints();
      let generation = inputs.generation();
      let landables =
        waypoints.type === 'ready'
          ? waypoints.items.filter((waypoint) =>
              LANDABLE_WAYPOINT_KINDS.includes(waypoint.properties.kind),
            )
          : [];
      untrack(() => (this.#arrivals = NO_ARRIVALS));
      if (landables.length === 0) return;
      return untrack(() => this.#subscribe(inputs.client, landables, generation));
    });
  }

  /** The arrivals by waypoint ID. A waypoint without a value has no entry. */
  get current(): ReadonlyMap<string, WaypointArrival> {
    return this.#arrivals;
  }

  #subscribe(client: UpdraftClient, landables: WaypointFeature[], generation: number) {
    let active = true;
    let request = 0;
    let subscription = client.subscribeArrivals(
      box(landables),
      (update) => {
        if (update.generation !== generation) return;
        let current = ++request;
        loadArrivals(update.url).then(
          (arrivals) => {
            if (active && current === request) this.#arrivals = arrivals;
          },
          (error: unknown) => {
            if (active) console.error('Failed to load inspector arrivals', error);
          },
        );
      },
      (error) => {
        if (!active) return;
        request += 1;
        this.#arrivals = NO_ARRIVALS;
        console.error('Inspector arrival subscription failed', error);
      },
    );
    return () => {
      active = false;
      void subscription.close().catch((error: unknown) => {
        console.error('Failed to close inspector arrival subscription', error);
      });
    };
  }
}

function box(waypoints: WaypointFeature[]): MapViewport {
  let longitudes = waypoints.map((waypoint) => waypoint.geometry.coordinates[0]);
  let latitudes = waypoints.map((waypoint) => waypoint.geometry.coordinates[1]);
  return [
    Math.min(...longitudes) - BOX_MARGIN_DEGREES,
    Math.min(...latitudes) - BOX_MARGIN_DEGREES,
    Math.max(...longitudes) + BOX_MARGIN_DEGREES,
    Math.max(...latitudes) + BOX_MARGIN_DEGREES,
  ];
}

async function loadArrivals(url: string): Promise<ReadonlyMap<string, WaypointArrival>> {
  let response = await fetch(url);
  if (!response.ok) throw new Error(`Arrival resource request failed with ${response.status}`);
  let data = (await response.json()) as FeatureCollection;
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Replaced as a whole.
  let arrivals = new Map<string, WaypointArrival>();
  for (let feature of data.features) {
    let properties = feature.properties ?? {};
    if (typeof properties.arrivalMarginMeters !== 'number') continue;
    arrivals.set(String(feature.id), {
      marginMeters: properties.arrivalMarginMeters,
      status: properties.arrivalStatus,
      stale: properties.arrivalStale === true,
    });
  }
  return arrivals;
}
