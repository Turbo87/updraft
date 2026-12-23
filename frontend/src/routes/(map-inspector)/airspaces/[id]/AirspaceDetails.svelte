<script lang="ts">
  import type * as GeoJSON from 'geojson';
  import type { GeoJSONSource, Map, MapEventType } from 'maplibre-gl';
  import type { WarningLevel } from '#lib/airspace-warning.js';
  import type { AirspaceFeature } from '#lib/airspace.js';
  import type { Instruments } from '#lib/protocol/generated/Instruments.js';
  import type { Locale } from '#lib/protocol/generated/Locale.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { HorizontalDistance } from './airspace-relation';

  import { onMount } from 'svelte';

  import AirspaceLimits from '#lib/AirspaceLimits.svelte';
  import Button from '#lib/Button.svelte';
  import { airspaceBand, airspaceOutlineStyle } from '#lib/map/airspace-style.js';
  import { m } from '#lib/paraglide/messages.js';
  import { relativeLimits, verticalRelation } from './airspace-relation';
  import AirspaceRadio from './AirspaceRadio.svelte';
  import AirspaceReference from './AirspaceReference.svelte';
  import AirspaceRelation from './AirspaceRelation.svelte';
  import AltitudeBar from './AltitudeBar.svelte';

  type QueryState =
    | { type: 'loading' }
    | { type: 'failed' }
    | { type: 'notFound' }
    | { type: 'ready'; airspace: AirspaceFeature };

  type Props = {
    units: UnitSettings;
    instruments: Instruments;
    /** The QNH in hPa. */
    qnh: number;
    /** `null` if the distance is unknown. */
    horizontalDistance: HorizontalDistance | null;
    /** The warning level of the airspace. It is not set if there is no warning. */
    warning?: WarningLevel;
    id: string;
    locale: Locale;
    map: Map;
    /** Receives the airspace while it is loaded. `undefined` otherwise. */
    airspace?: AirspaceFeature;
  };

  let {
    units,
    instruments,
    qnh,
    horizontalDistance,
    warning,
    id,
    locale,
    map,
    airspace = $bindable(),
  }: Props = $props();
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
    {let properties = $derived(queryState.airspace.properties)}
    {let limits = $derived(
      relativeLimits(properties.lowerLimit, properties.upperLimit, instruments, qnh),
    )}
    {let outlineColor = $derived(airspaceOutlineStyle(properties.type).color)}
    <div class="overview">
      <AirspaceRelation
        {horizontalDistance}
        vertical={verticalRelation(limits)}
        altitudeUnit={units.altitude}
        distanceUnit={units.distance}
        {warning}
      />
      <AltitudeBar
        {limits}
        altitudeAgl={instruments.altitudeAgl}
        {outlineColor}
        fillColor={airspaceBand(properties.type, properties.icaoClass)?.color ?? outlineColor}
      />
      <div class="limits">
        <AirspaceLimits
          upper={properties.upperLimit}
          lower={properties.lowerLimit}
          altitudeUnit={units.altitude}
          large
        />
      </div>
    </div>
    <AirspaceRadio
      frequencies={properties.frequencies}
      transponderSettings={properties.transponderSettings}
    />
    <AirspaceReference {properties} altitudeUnit={units.altitude} {qnh} {locale} />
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

  .overview {
    display: flex;
    gap: var(--space-2);
  }

  .limits {
    display: flex;
    flex: none;
    align-items: center;
    padding-inline: var(--space-1);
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
