import type { AirspaceFeature, AirspaceLimit } from '#lib/airspace.js';
import type { NearbyFeatures, UpdraftClient } from '#lib/client/index.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun.js';
import type { AirspaceStore } from '#lib/stores/airspace.svelte.js';
import type { TrafficStore } from '#lib/stores/traffic.svelte.js';
import type { TrailStore } from '#lib/stores/trail.svelte.js';
import type { WaypointsStore } from '#lib/stores/waypoints.svelte.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { untrack } from 'svelte';

import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
import { LANDABLE_WAYPOINT_KINDS } from '#lib/waypoints.js';

/**
 * A traffic target that the inspection found at the selected position.
 *
 * `target` keeps the last known state after the target leaves the traffic
 * store. `available` tells whether the store still has the target.
 */
export type RetainedTraffic = {
  id: string;
  target: PublishedTrafficTarget;
  available: boolean;
};

/** The objects at the selected position, or `loading` until the search ends. */
export type InspectionResult<T> = { type: 'loading' } | { type: 'ready'; items: T[] };

/** The waypoint result. `failed` means that the search failed. */
export type WaypointInspectionResult = InspectionResult<WaypointFeature> | { type: 'failed' };

type Inputs = {
  client: UpdraftClient;
  /** The selected position. `null` for invalid route coordinates. */
  position: () => LatLon | null;
  /** The search radius for waypoints in meters. `undefined` until it is known. */
  waypointRadiusMeters: () => number | undefined;
  /** The search radius for traffic in meters. `undefined` until it is known. */
  trafficRadiusMeters: () => number | undefined;
  /**
   * The search radius for engine markers in meters. `undefined` until it is known, and at a zoom
   * without markers.
   */
  engineRunRadiusMeters: () => number | undefined;
  /**
   * The terrain elevation at the selected position in meters MSL, `null`
   * without terrain, or `undefined` until it is known.
   */
  groundElevation: () => number | null | undefined;
  /** Changes when a replay starts or ends, which replaces the traffic. */
  modeNumber: () => number;
  airspace: AirspaceStore;
  waypoints: WaypointsStore;
  traffic: TrafficStore;
  trail: TrailStore;
};

type FeatureSearch =
  { type: 'loading' } | { type: 'failed' } | { type: 'ready'; features: NearbyFeatures };

const LOADING = { type: 'loading' } as const;

/**
 * Finds the engine runs, airspaces, waypoints, and traffic at one selected map
 * position.
 *
 * The backend finds the airspaces and the waypoints. The traffic and the engine
 * runs come from their stores, which already have all of them. No search
 * depends on the rendered map.
 *
 * Create it during component initialization. Its effects search again when the
 * position, the radius, or a catalog generation changes. They also search the
 * traffic again when a replay starts or ends.
 */
export class MapInspection {
  #search = $state.raw<FeatureSearch>(LOADING);
  #traffic = $state.raw<InspectionResult<RetainedTraffic>>(LOADING);
  /** The starts of the found engine runs. A start identifies its run. */
  #engineRunStarts = $state.raw<number[]>([]);
  #inputs: Inputs;
  #airspaceGeneration = $derived.by(() => this.#inputs.airspace.current.generation);
  #waypointGeneration = $derived.by(() => this.#inputs.waypoints.current.generation);
  // A derived value changes only for a new elevation, not for each new inspection.
  #groundElevation = $derived.by(() => this.#inputs.groundElevation());

  /** Sorted by lower limit, then by upper limit, then in catalog order. */
  #airspaces = $derived.by((): InspectionResult<AirspaceFeature> => {
    let search = this.#search;
    let groundElevation = this.#groundElevation;
    if (search.type === 'failed') return { type: 'ready', items: [] };
    if (search.type === 'loading' || groundElevation === undefined) return LOADING;
    return {
      type: 'ready',
      items: search.features.airspaces.toSorted(
        (a, b) =>
          compareLimits(a.properties.lowerLimit, b.properties.lowerLimit, groundElevation) ||
          compareLimits(a.properties.upperLimit, b.properties.upperLimit, groundElevation),
      ),
    };
  });

  /** Landable waypoints first, and the closest waypoint first in each group. */
  #waypoints = $derived.by((): WaypointInspectionResult => {
    let search = this.#search;
    if (search.type !== 'ready') return search;
    return { type: 'ready', items: search.features.waypoints.toSorted(compareLandableFirst) };
  });

  #engineRuns = $derived.by(() => {
    let { engineRuns } = this.#inputs.trail;
    let runs = this.#engineRunStarts.map((start) => engineRuns.find((run) => run.start === start));
    return runs.filter((run) => run !== undefined);
  });

  constructor(inputs: Inputs) {
    this.#inputs = inputs;

    $effect(() => {
      let position = inputs.position();
      let radius = inputs.waypointRadiusMeters();
      void this.#airspaceGeneration;
      void this.#waypointGeneration;
      this.#search = LOADING;
      if (!position || radius === undefined) return;
      if (!inputs.airspace.initialized || !inputs.waypoints.initialized) return;
      return untrack(() => this.#findFeatures(position, radius));
    });

    $effect(() => {
      let position = inputs.position();
      let radius = inputs.trafficRadiusMeters();
      void inputs.modeNumber();
      this.#traffic = LOADING;
      if (!position || radius === undefined || !inputs.traffic.initialized) return;
      return untrack(() => this.#captureTraffic(position, radius));
    });

    $effect(() => {
      let position = inputs.position();
      let radius = inputs.engineRunRadiusMeters();
      this.#engineRunStarts =
        position && radius !== undefined
          ? inputs.trail.segments.engineRunsNear(position, radius)
          : [];
    });
  }

  /**
   * The engine runs with a marker at the position, the closest marker first. The list keeps the runs
   * of the first search while the trail moves with the wind. It gets the later stop of a run, and it
   * loses a run that the flight recording does not have any more, also after the end of a replay.
   */
  get engineRuns(): TrailEngineRun[] {
    return this.#engineRuns;
  }

  get traffic(): InspectionResult<RetainedTraffic> {
    return this.#traffic;
  }

  get waypoints(): WaypointInspectionResult {
    return this.#waypoints;
  }

  get airspaces(): InspectionResult<AirspaceFeature> {
    return this.#airspaces;
  }

  /** Searches once. The returned function discards a result that arrives later. */
  #findFeatures(position: LatLon, waypointRadiusMeters: number): () => void {
    let active = true;
    this.#inputs.client.nearbyFeatures(position, waypointRadiusMeters).then(
      (features) => {
        if (active) this.#search = { type: 'ready', features };
      },
      (error: unknown) => {
        if (!active) return;
        console.warn('Failed to find the nearby features', error);
        this.#search = { type: 'failed' };
      },
    );
    return () => {
      active = false;
    };
  }

  /**
   * Captures the traffic targets within the radius once.
   *
   * Later traffic updates refresh the captured targets but add no new targets.
   *
   * The target that the store received last is first.
   */
  #captureTraffic(position: LatLon, radiusMeters: number): () => void {
    let { traffic } = this.#inputs;
    let hits = [...traffic.current.values()].filter(
      (target) =>
        calculateDistanceAndBearing(position, target.position).distanceMeters <= radiusMeters,
    );
    this.#traffic = {
      type: 'ready',
      items: hits.reverse().map((target) => ({ id: target.id, target, available: true })),
    };

    return traffic.subscribe((_update, currentTargets) => {
      if (this.#traffic.type === 'loading') return;
      this.#traffic = {
        type: 'ready',
        items: refreshRetainedTraffic(this.#traffic.items, currentTargets),
      };
    });
  }
}

/** Orders two airspace limits from low to high. Two unlimited limits are equal. */
function compareLimits(a: AirspaceLimit, b: AirspaceLimit, groundElevation: number | null): number {
  let metersA = limitMeters(a, groundElevation);
  let metersB = limitMeters(b, groundElevation);
  return metersA === metersB ? 0 : metersA - metersB;
}

/**
 * Converts an airspace limit to meters MSL for sorting.
 *
 * An AGL limit counts from the terrain elevation at the selected position.
 * Without terrain, it counts as if the ground were at 0 m MSL. A flight level
 * counts as its pressure altitude.
 */
function limitMeters(limit: AirspaceLimit, groundElevation: number | null): number {
  if ('unlimited' in limit) return Infinity;
  let meters =
    limit.unit === 0 ? limit.value : limit.value * FEET_PER_UNIT[limit.unit] * METERS_PER_FOOT;
  return limit.referenceDatum === AGL ? meters + (groundElevation ?? 0) : meters;
}

/** The `referenceDatum` of a limit above ground level. */
const AGL = 0;

const METERS_PER_FOOT = 0.3048;
/** The feet in one limit unit: feet (`1`) or flight levels (`6`). */
const FEET_PER_UNIT = { 1: 1, 6: 100 };

function compareLandableFirst(a: WaypointFeature, b: WaypointFeature): number {
  return Number(isLandable(b)) - Number(isLandable(a));
}

function isLandable(waypoint: WaypointFeature): boolean {
  return LANDABLE_WAYPOINT_KINDS.includes(waypoint.properties.kind);
}

function refreshRetainedTraffic(
  retainedTraffic: RetainedTraffic[],
  currentTargets: ReadonlyMap<string, PublishedTrafficTarget>,
): RetainedTraffic[] {
  return retainedTraffic.map((retained) => {
    let target = currentTargets.get(retained.id);
    return target
      ? { id: retained.id, target, available: true }
      : { ...retained, available: false };
  });
}
