import type { Feature, FeatureCollection } from 'geojson';
import type { GeoJSONSource, MapEventType, Map as MapLibreMap } from 'maplibre-gl';
import type { AirspaceLimit, AirspaceProperties } from '#lib/airspace.js';
import type { MapState } from '#lib/map-state.svelte.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { AirspaceStore } from '#lib/stores/airspace.svelte.js';
import type { TrafficStore } from '#lib/stores/traffic.svelte.js';
import type { WaypointsStore } from '#lib/stores/waypoints.svelte.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { untrack } from 'svelte';

import { LANDABLE_WAYPOINT_KINDS } from '#lib/waypoints.js';

/**
 * An airspace that the inspection found, as the full feature of the airspace source.
 *
 * Rendered hit features are clipped to tiles and keep nested properties, such
 * as the limits, only as JSON strings.
 */
export type InspectedAirspace = Feature<Feature['geometry'], AirspaceProperties>;

/**
 * A traffic target that the inspection found at the selected position.
 *
 * `target` keeps the last known state after the target leaves the traffic
 * store. `available` tells whether the store still has the target.
 */
export type RetainedTraffic = {
  id: string;
  target: PublishedTrafficTarget | null;
  available: boolean;
};

/** The map features at the selected position, or `loading` until the query has run. */
export type InspectionResult<T> = { type: 'loading' } | { type: 'ready'; items: T[] };

/** The waypoint result. `failed` means that the map could not load the waypoint source. */
export type WaypointInspectionResult = InspectionResult<WaypointFeature> | { type: 'failed' };

type Inputs = {
  /** The map to query. `undefined` until the map shows the selected position. */
  map: () => MapLibreMap | undefined;
  /** The selected position. `null` for invalid route coordinates. */
  position: () => LatLon | null;
  /**
   * The terrain elevation at the selected position in meters MSL, `null`
   * without terrain, or `undefined` until it is known.
   */
  groundElevation: () => number | null | undefined;
  airspace: AirspaceStore;
  waypoints: WaypointsStore;
  waypointSourceStatus: () => MapState['waypointSourceStatus'];
  traffic: TrafficStore;
};

const LOADING = { type: 'loading' } as const;

/**
 * Queries the MapLibre hit layers at one selected map position.
 *
 * Create it during component initialization. Its effects run the queries again
 * when the map, the position or a data generation changes.
 */
export class MapInspection {
  #airspaces = $state.raw<InspectionResult<InspectedAirspace>>(LOADING);
  #waypoints = $state.raw<WaypointInspectionResult>(LOADING);
  #traffic = $state.raw<InspectionResult<RetainedTraffic>>(LOADING);
  #inputs: Inputs;
  #airspaceGeneration = $derived.by(() => this.#inputs.airspace.current.generation);
  // A derived value changes only for a new elevation, not for each new inspection.
  #groundElevation = $derived.by(() => this.#inputs.groundElevation());
  #waypointGeneration = $derived.by(() => this.#inputs.waypoints.current.generation);
  #hasActiveWaypointSource = $derived.by(() =>
    this.#inputs.waypoints.current.sources.some((source) => source.type === 'active'),
  );

  constructor(inputs: Inputs) {
    this.#inputs = inputs;

    $effect(() => {
      let map = inputs.map();
      let position = inputs.position();
      let generation = this.#airspaceGeneration;
      let groundElevation = this.#groundElevation;
      this.#airspaces = LOADING;
      if (!map || !position || !inputs.airspace.initialized || groundElevation === undefined)
        return;
      return untrack(() => this.#queryAirspaces(map, position, generation, groundElevation));
    });

    $effect(() => {
      let map = inputs.map();
      let position = inputs.position();
      let status = inputs.waypointSourceStatus();
      void this.#waypointGeneration;
      if (!map || !position || !inputs.waypoints.initialized) {
        this.#waypoints = LOADING;
      } else if (!this.#hasActiveWaypointSource) {
        this.#waypoints = { type: 'ready', items: [] };
      } else if (status === 'failed') {
        this.#waypoints = { type: 'failed' };
      } else {
        this.#waypoints = LOADING;
        if (status === 'ready') return untrack(() => this.#queryWaypoints(map, position));
      }
    });

    $effect(() => {
      let map = inputs.map();
      let position = inputs.position();
      this.#traffic = LOADING;
      if (!map || !position || !inputs.traffic.initialized) return;
      return untrack(() => this.#queryTraffic(map, position));
    });
  }

  get traffic(): InspectionResult<RetainedTraffic> {
    return this.#traffic;
  }

  get waypoints(): WaypointInspectionResult {
    return this.#waypoints;
  }

  get airspaces(): InspectionResult<InspectedAirspace> {
    return this.#airspaces;
  }

  /**
   * Queries the airspace hits and loads their full features from the source.
   *
   * The result stays `loading` until the features load. A new query discards
   * the features of an earlier one.
   *
   * The airspaces are sorted by lower limit. Airspaces with equal lower limits
   * keep the hit order.
   */
  #queryAirspaces(
    map: MapLibreMap,
    position: LatLon,
    generation: number,
    groundElevation: number | null,
  ): () => void {
    let { airspace } = this.#inputs;
    let request = 0;
    let loadingRequest: number | undefined;
    let query = () => {
      if (this.#airspaces.type === 'ready' || loadingRequest === request) return;

      if (!airspace.current.sources.some((source) => source.type === 'active')) {
        this.#airspaces = { type: 'ready', items: [] };
        return;
      }

      if (
        !map.isStyleLoaded() ||
        !map.getSource('airspace') ||
        !map.isSourceLoaded('airspace') ||
        !map.getLayer('airspace-hit')
      ) {
        return;
      }

      let point = map.project([position.longitudeDegrees, position.latitudeDegrees]);
      let ids = [
        // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Local, not rendered.
        ...new Set(
          map
            .queryRenderedFeatures(point, { layers: ['airspace-hit'] })
            .map((feature) => String(feature.id))
            .filter((id) => id.startsWith(`${generation}:`)),
        ),
      ];
      if (ids.length === 0) {
        this.#airspaces = { type: 'ready', items: [] };
        return;
      }

      let current = request;
      loadingRequest = current;
      map
        .getSource<GeoJSONSource>('airspace')!
        .getData()
        .then(
          (data) => {
            if (current !== request) return;
            // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Local, not rendered.
            let features = new Map(
              (data as FeatureCollection).features.map((feature) => [String(feature.id), feature]),
            );
            this.#airspaces = {
              type: 'ready',
              items: (ids.flatMap((id) => features.get(id) ?? []) as InspectedAirspace[]).sort(
                (a, b) =>
                  limitMeters(a.properties.lowerLimit, groundElevation) -
                  limitMeters(b.properties.lowerLimit, groundElevation),
              ),
            };
          },
          (error: unknown) => {
            if (current !== request) return;
            console.warn('Failed to load the inspected airspaces', error);
            this.#airspaces = { type: 'ready', items: [] };
          },
        );
    };

    // The style is not loaded while any source loads, so the query can only run
    // after the last source finishes, which need not be the airspace source.
    let handleSourceData = (event: MapEventType['sourcedata']) => {
      // Only a `content` event means new data. A camera move sends the other events.
      if (event.sourceId === 'airspace' && event.sourceDataType === 'content') {
        request += 1;
        this.#airspaces = LOADING;
      }
      query();
    };

    let handleError = (event: MapEventType['error']) => {
      if ('sourceId' in event && event.sourceId === 'airspace') {
        request += 1;
        this.#airspaces = { type: 'ready', items: [] };
      }
    };

    map.on('styledata', query);
    map.on('sourcedata', handleSourceData);
    map.on('error', handleError);
    query();

    return () => {
      request += 1;
      map.off('styledata', query);
      map.off('sourcedata', handleSourceData);
      map.off('error', handleError);
    };
  }

  /**
   * Queries the waypoints once, when the source and its hit layer are loaded.
   *
   * A later pan or zoom keeps the result. A pan can move the position off the
   * visible map, and the hit circle has a fixed size in pixels, so a zoom
   * changes the area that it covers.
   *
   * Landable waypoints come first. Each group keeps the hit order.
   */
  #queryWaypoints(map: MapLibreMap, position: LatLon): () => void {
    let query = () => {
      if (!map.getLayer('waypoint-hit') || !map.isSourceLoaded('waypoints')) return;

      let point = map.project([position.longitudeDegrees, position.latitudeDegrees]);
      let hits = map.queryRenderedFeatures(point, { layers: ['waypoint-hit'] });
      // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Local, not rendered.
      let byId = new Map(
        hits.map((feature) => [
          feature.properties.id,
          {
            type: 'Feature',
            geometry: feature.geometry,
            properties: feature.properties,
          } as WaypointFeature,
        ]),
      );
      this.#waypoints = { type: 'ready', items: [...byId.values()].sort(compareLandableFirst) };
      map.off('idle', query);
    };

    map.on('idle', query);
    query();
    return () => map.off('idle', query);
  }

  /**
   * Captures the traffic targets at the position once.
   *
   * The capture waits for the next `idle` event, because the traffic map source
   * gets a store update only after a delay. Until then, the source can report
   * that it is loaded while it still holds the earlier targets. Later traffic
   * updates refresh the captured targets but add no new targets.
   */
  #queryTraffic(map: MapLibreMap, position: LatLon): () => void {
    let { traffic } = this.#inputs;
    let query = () => {
      if (!map.getLayer('traffic-hit')) return;

      let point = map.project([position.longitudeDegrees, position.latitudeDegrees]);
      let ids = map.queryRenderedFeatures(point, { layers: ['traffic-hit'] }).map(({ id }) => {
        if (typeof id !== 'string') throw new TypeError('Traffic hit feature has no string ID');
        return id;
      });
      this.#traffic = { type: 'ready', items: createRetainedTraffic(ids, traffic.current) };
      map.off('idle', query);
    };

    map.on('idle', query);
    // A map that is already idle fires `idle` again only after a new frame.
    map.triggerRepaint();
    let unsubscribe = traffic.subscribe((_update, currentTargets) => {
      if (this.#traffic.type === 'loading') return;
      this.#traffic = {
        type: 'ready',
        items: refreshRetainedTraffic(this.#traffic.items, currentTargets),
      };
    });

    return () => {
      map.off('idle', query);
      unsubscribe();
    };
  }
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

function createRetainedTraffic(
  ids: string[],
  currentTargets: ReadonlyMap<string, PublishedTrafficTarget>,
): RetainedTraffic[] {
  return ids.map((id) => {
    let target = currentTargets.get(id) ?? null;
    return { id, target, available: target !== null };
  });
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
