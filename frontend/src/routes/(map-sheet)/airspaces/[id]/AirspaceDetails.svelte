<script lang="ts">
  import type * as GeoJSON from 'geojson';
  import type { GeoJSONSource, Map, MapEventType } from 'maplibre-gl';
  import type { AirspaceFeature } from '#lib/airspace.js';
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { Locale } from '#lib/protocol/generated/Locale.js';

  import { onMount } from 'svelte';

  import AirspaceLimits from '#lib/AirspaceLimits.svelte';
  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import AirspaceRadio from './AirspaceRadio.svelte';
  import AirspaceReference from './AirspaceReference.svelte';

  type QueryState =
    | { type: 'loading' }
    | { type: 'failed' }
    | { type: 'notFound' }
    | { type: 'ready'; airspace: AirspaceFeature };

  type Props = {
    altitudeUnit: AltitudeUnit;
    /** The QNH in hPa. */
    qnh: number;
    id: string;
    locale: Locale;
    map: Map;
    /** Receives the airspace while it is loaded. `undefined` otherwise. */
    airspace?: AirspaceFeature;
  };

  let { altitudeUnit, qnh, id, locale, map, airspace = $bindable() }: Props = $props();
  let queryState = $state.raw<QueryState>({ type: 'loading' });
  let activeRequest = 0;
  let querying = false;

  $effect.pre(() => {
    airspace = queryState.type === 'ready' ? queryState.airspace : undefined;
  });

  async function queryAirspace() {
    if (queryState.type !== 'loading' || querying) return;

    let source = map.getSource<GeoJSONSource>('airspace');
    if (!source || !map.isSourceLoaded('airspace')) return;

    let request = ++activeRequest;
    querying = true;
    try {
      let data = (await source.getData()) as GeoJSON.FeatureCollection;
      if (request !== activeRequest) return;

      let feature = data.features.find((candidate) => candidate.id === id);
      queryState = feature
        ? { type: 'ready', airspace: feature as AirspaceFeature }
        : { type: 'notFound' };
    } catch {
      if (request === activeRequest) queryState = { type: 'failed' };
    } finally {
      if (request === activeRequest) querying = false;
    }
  }

  function handleMapError(event: MapEventType['error']) {
    if ('sourceId' in event && event.sourceId === 'airspace') {
      activeRequest += 1;
      querying = false;
      queryState = { type: 'failed' };
    }
  }

  function retry() {
    queryState = { type: 'loading' };
    queryAirspace();
  }

  onMount(() => {
    map.on('styledata', queryAirspace);
    map.on('sourcedata', queryAirspace);
    map.on('error', handleMapError);
    queryAirspace();

    return () => {
      activeRequest += 1;
      map.off('styledata', queryAirspace);
      map.off('sourcedata', queryAirspace);
      map.off('error', handleMapError);
      airspace = undefined;
    };
  });
</script>

<div class="details">
  {#if queryState.type === 'loading'}
    <p class="status">{m.airspace_details_loading()}</p>
  {:else if queryState.type === 'failed'}
    <div class="status">
      <p>{m.airspace_details_failed()}</p>
      <Button variant="secondary" onclick={retry}>{m.retry()}</Button>
    </div>
  {:else if queryState.type === 'notFound'}
    <p class="status">{m.airspace_not_found()}</p>
  {:else}
    {@const properties = queryState.airspace.properties}
    <div class="limits">
      <AirspaceLimits
        upper={properties.upperLimit}
        lower={properties.lowerLimit}
        {altitudeUnit}
        large
      />
    </div>
    <AirspaceRadio
      frequencies={properties.frequencies}
      transponderSettings={properties.transponderSettings}
    />
    <AirspaceReference {properties} {altitudeUnit} {qnh} {locale} />
  {/if}
</div>

<style>
  .details {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4) var(--space-6);
  }

  p {
    margin: 0;
  }

  .limits {
    display: flex;
    justify-content: center;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-card);
    background: var(--color-control-surface-raised);
  }

  .status {
    color: var(--color-text-muted);
    font: var(--text-body);
  }

  div.status {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-4);
  }
</style>
