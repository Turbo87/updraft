import type { MapEventType, Map as MapLibreMap } from 'maplibre-gl';
import type { AirspaceProperties } from '#lib/airspace.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { AirspaceStore } from '#lib/stores/airspace.svelte.js';

import { untrack } from 'svelte';

/**
 * The airspace properties that a rendered hit feature keeps.
 *
 * MapLibre returns nested properties, such as the limits, as JSON strings.
 */
export type InspectedAirspace = Pick<AirspaceProperties, 'id' | 'name' | 'type' | 'icaoClass'>;

/** The map features at the selected position, or `loading` until the query has run. */
export type InspectionResult<T> = { type: 'loading' } | { type: 'ready'; items: T[] };

type Inputs = {
  /** The map to query. `undefined` until the map shows the selected position. */
  map: () => MapLibreMap | undefined;
  /** The selected position. `null` for invalid route coordinates. */
  position: () => LatLon | null;
  airspace: AirspaceStore;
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
  #inputs: Inputs;
  #airspaceGeneration = $derived.by(() => this.#inputs.airspace.current.generation);

  constructor(inputs: Inputs) {
    this.#inputs = inputs;

    $effect(() => {
      let map = inputs.map();
      let position = inputs.position();
      let generation = this.#airspaceGeneration;
      this.#airspaces = LOADING;
      if (!map || !position || !inputs.airspace.initialized) return;
      return untrack(() => this.#queryAirspaces(map, position, generation));
    });
  }

  get airspaces(): InspectionResult<InspectedAirspace> {
    return this.#airspaces;
  }

  #queryAirspaces(map: MapLibreMap, position: LatLon, generation: number): () => void {
    let { airspace } = this.#inputs;
    let query = () => {
      if (this.#airspaces.type === 'ready') return;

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
      this.#airspaces = {
        type: 'ready',
        items: map
          .queryRenderedFeatures(point, { layers: ['airspace-hit'] })
          .filter((feature) => String(feature.id).startsWith(`${generation}:`))
          .map((feature) => feature.properties as InspectedAirspace),
      };
    };

    // The style is not loaded while any source loads, so the query can only run
    // after the last source finishes, which need not be the airspace source.
    let handleSourceData = (event: MapEventType['sourcedata']) => {
      if (event.sourceId === 'airspace') this.#airspaces = LOADING;
      query();
    };

    let handleError = (event: MapEventType['error']) => {
      if ('sourceId' in event && event.sourceId === 'airspace') {
        this.#airspaces = { type: 'ready', items: [] };
      }
    };

    map.on('styledata', query);
    map.on('sourcedata', handleSourceData);
    map.on('error', handleError);
    query();

    return () => {
      map.off('styledata', query);
      map.off('sourcedata', handleSourceData);
      map.off('error', handleError);
    };
  }
}
