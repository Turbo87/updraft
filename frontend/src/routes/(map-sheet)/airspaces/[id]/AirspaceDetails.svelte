<script lang="ts">
  import type * as GeoJSON from 'geojson';
  import type { GeoJSONSource, Map, MapEventType } from 'maplibre-gl';
  import type { AirspaceLimit, AirspaceProperties } from '#lib/airspace.js';
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { Locale } from '#lib/protocol/generated/Locale.js';

  import { onMount } from 'svelte';

  import { formatAirspaceLimit } from '#lib/airspace.js';
  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ResponsiveCard from '#lib/ResponsiveCard.svelte';
  import ValueTile from '#lib/ValueTile.svelte';
  import {
    formatAirspaceActivity,
    formatAirspaceClass,
    formatAirspaceDateTime,
    formatAirspaceDay,
    formatAirspaceTime,
    formatAirspaceType,
  } from './airspace-format';

  type QueryState =
    | { type: 'loading' }
    | { type: 'failed' }
    | { type: 'notFound' }
    | { type: 'ready'; properties: AirspaceProperties };

  type Props = {
    altitudeUnit: AltitudeUnit;
    id: string;
    locale: Locale;
    map: Map;
    /** Receives the name of the airspace, or `undefined` until the airspace is loaded. */
    name?: string;
  };

  let { altitudeUnit, id, locale, map, name = $bindable() }: Props = $props();
  let queryState = $state.raw<QueryState>({ type: 'loading' });
  let activeRequest = 0;
  let querying = false;

  $effect.pre(() => {
    name =
      queryState.type === 'ready'
        ? (queryState.properties.name ?? m.unnamed_airspace())
        : undefined;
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
        ? { type: 'ready', properties: feature.properties as AirspaceProperties }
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

  function booleanValue(value: boolean): string {
    return value ? m.yes_value() : m.no_value();
  }

  function limitSummary(limit: AirspaceLimit): { value: string; unit?: string } {
    let formatted = formatAirspaceLimit(limit, altitudeUnit);
    let numericLimit = formatted.match(/^(-?\d+) (.+)$/);
    return numericLimit ? { value: numericLimit[1], unit: numericLimit[2] } : { value: formatted };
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
      name = undefined;
    };
  });
</script>

<div class="details">
  {#if queryState.type === 'loading'}
    <Card>
      <p class="empty-state">{m.airspace_details_loading()}</p>
    </Card>
  {:else if queryState.type === 'failed'}
    <Card>
      <div class="empty-state">
        <p>{m.airspace_details_failed()}</p>
        <Button variant="secondary" onclick={retry}>{m.retry()}</Button>
      </div>
    </Card>
  {:else if queryState.type === 'notFound'}
    <Card>
      <p class="empty-state">{m.airspace_not_found()}</p>
    </Card>
  {:else}
    {let properties = queryState.properties}
    {let countries = Array.isArray(properties.country)
      ? properties.country
      : properties.country
        ? [properties.country]
        : []}
    {let upperLimit = formatAirspaceLimit(properties.upperLimit, altitudeUnit)}
    {let lowerLimit = formatAirspaceLimit(properties.lowerLimit, altitudeUnit)}

    <Card>
      <div class:without-class={properties.icaoClass === 8} class="summary">
        <ValueTile
          {...limitSummary(properties.upperLimit)}
          --value-tile-value-font="var(--text-value-sm)"
          class="summary-value"
          label={m.airspace_upper_summary_label()}
        />
        <ValueTile
          {...limitSummary(properties.lowerLimit)}
          --value-tile-value-font="var(--text-value-sm)"
          class="summary-value"
          label={m.airspace_lower_summary_label()}
        />
        {#if properties.icaoClass !== 8}
          <ValueTile
            --value-tile-value-font="var(--text-value-sm)"
            class="summary-value"
            label={m.airspace_class_summary_label()}
            value={'ABCDEFG'[properties.icaoClass] ??
              formatAirspaceClass(properties.icaoClass, locale)}
          />
        {/if}
      </div>
    </Card>

    <section>
      <h2>{m.classification_heading()}</h2>
      <ResponsiveCard>
        <dl class="detail-card">
          <div>
            <dt>{m.airspace_type_label()}</dt>
            <dd>{formatAirspaceType(properties.type, locale)}</dd>
          </div>
          {#if properties.icaoClass !== 8}
            <div>
              <dt>{m.icao_class_label()}</dt>
              <dd>{formatAirspaceClass(properties.icaoClass, locale)}</dd>
            </div>
          {/if}
          {#if properties.activity !== undefined}
            <div>
              <dt>{m.activity_label()}</dt>
              <dd>{formatAirspaceActivity(properties.activity, locale)}</dd>
            </div>
          {/if}
        </dl>
      </ResponsiveCard>
    </section>

    {#if properties.upperLimitMax || properties.lowerLimitMin}
      <section>
        <h2>{m.vertical_limits_heading()}</h2>
        <ResponsiveCard>
          <dl class="detail-card">
            <div>
              <dt>{m.upper_limit_label()}</dt>
              <dd class="numeric">
                {properties.upperLimitMax
                  ? m.airspace_limit_maximum({
                      limit: upperLimit,
                      maximum: formatAirspaceLimit(properties.upperLimitMax, altitudeUnit),
                    })
                  : upperLimit}
              </dd>
            </div>
            <div>
              <dt>{m.lower_limit_label()}</dt>
              <dd class="numeric">
                {properties.lowerLimitMin
                  ? m.airspace_limit_minimum({
                      limit: lowerLimit,
                      minimum: formatAirspaceLimit(properties.lowerLimitMin, altitudeUnit),
                    })
                  : lowerLimit}
              </dd>
            </div>
          </dl>
        </ResponsiveCard>
      </section>
    {/if}

    {#if countries.length > 0}
      <section>
        <h2>{m.countries_heading()}</h2>
        <ResponsiveCard>
          <ul class="country-card">
            {#each countries as country (country)}
              <li>{country}</li>
            {/each}
          </ul>
        </ResponsiveCard>
      </section>
    {/if}

    {#if properties.frequencies?.length || properties.transponderSettings?.length}
      <section>
        <h2>{m.communications_heading()}</h2>
        <ResponsiveCard>
          <dl class="detail-card">
            {#each properties.frequencies ?? [] as frequency (frequency)}
              <div>
                <dt>{frequency.name ?? m.frequency_label()}</dt>
                <dd class="numeric">{frequency.value} MHz</dd>
              </div>
              {#if frequency.primary !== undefined}
                <div>
                  <dt>{m.primary_label()}</dt>
                  <dd>{booleanValue(frequency.primary)}</dd>
                </div>
              {/if}
              {#if frequency.remarks}
                <div>
                  <dt>{m.remarks_label()}</dt>
                  <dd>{frequency.remarks}</dd>
                </div>
              {/if}
            {/each}
            {#each properties.transponderSettings ?? [] as setting (setting)}
              <div>
                <dt>{m.transponder_code_label()}</dt>
                <dd class="numeric">{setting.code}</dd>
              </div>
              <div>
                <dt>{m.primary_label()}</dt>
                <dd>{booleanValue(setting.primary)}</dd>
              </div>
              {#if setting.remarks}
                <div>
                  <dt>{m.remarks_label()}</dt>
                  <dd>{setting.remarks}</dd>
                </div>
              {/if}
            {/each}
          </dl>
        </ResponsiveCard>
      </section>
    {/if}

    {#if properties.onDemand !== undefined || properties.onRequest !== undefined || properties.byNotam !== undefined || properties.specialAgreement !== undefined || properties.requestCompliance !== undefined || properties.activeFrom || properties.activeUntil || properties.hoursOfOperation}
      <section>
        <h2>{m.activation_heading()}</h2>
        <ResponsiveCard>
          <dl class="detail-card">
            {#if properties.onDemand !== undefined}
              <div>
                <dt>{m.on_demand_label()}</dt>
                <dd>{booleanValue(properties.onDemand)}</dd>
              </div>
            {/if}
            {#if properties.onRequest !== undefined}
              <div>
                <dt>{m.on_request_label()}</dt>
                <dd>{booleanValue(properties.onRequest)}</dd>
              </div>
            {/if}
            {#if properties.byNotam !== undefined}
              <div>
                <dt>{m.by_notam_label()}</dt>
                <dd>{booleanValue(properties.byNotam)}</dd>
              </div>
            {/if}
            {#if properties.specialAgreement !== undefined}
              <div>
                <dt>{m.special_agreement_label()}</dt>
                <dd>{booleanValue(properties.specialAgreement)}</dd>
              </div>
            {/if}
            {#if properties.requestCompliance !== undefined}
              <div>
                <dt>{m.request_compliance_label()}</dt>
                <dd>{booleanValue(properties.requestCompliance)}</dd>
              </div>
            {/if}
            {#if properties.activeFrom}
              <div>
                <dt>{m.active_from_label()}</dt>
                <dd class="numeric">{formatAirspaceDateTime(properties.activeFrom, locale)}</dd>
              </div>
            {/if}
            {#if properties.activeUntil}
              <div>
                <dt>{m.active_until_label()}</dt>
                <dd class="numeric">{formatAirspaceDateTime(properties.activeUntil, locale)}</dd>
              </div>
            {/if}
          </dl>
        </ResponsiveCard>

        {#if properties.hoursOfOperation}
          <h3>{m.operating_hours_heading()}</h3>
          {#each properties.hoursOfOperation.operatingHours as period (period)}
            <div class="operating-period">
              <h4>{formatAirspaceDay(period.dayOfWeek, locale)}</h4>
              <ResponsiveCard>
                <dl class="detail-card">
                  <div>
                    <dt>{m.start_time_label()}</dt>
                    <dd class="numeric">
                      {#if period.sunrise}
                        {m.sunrise_value()}
                      {:else if period.startTime}
                        {formatAirspaceTime(period.startTime)}
                      {:else}
                        {m.unspecified_time_value()}
                      {/if}
                    </dd>
                  </div>
                  <div>
                    <dt>{m.end_time_label()}</dt>
                    <dd class="numeric">
                      {#if period.sunset}
                        {m.sunset_value()}
                      {:else if period.endTime}
                        {formatAirspaceTime(period.endTime)}
                      {:else}
                        {m.unspecified_time_value()}
                      {/if}
                    </dd>
                  </div>
                  <div>
                    <dt>{m.by_notam_label()}</dt>
                    <dd>{booleanValue(period.byNotam)}</dd>
                  </div>
                  <div>
                    <dt>{m.public_holidays_excluded_label()}</dt>
                    <dd>{booleanValue(period.publicHolidaysExcluded)}</dd>
                  </div>
                  {#if period.remarks}
                    <div>
                      <dt>{m.remarks_label()}</dt>
                      <dd>{period.remarks}</dd>
                    </div>
                  {/if}
                </dl>
              </ResponsiveCard>
            </div>
          {/each}
          {#if properties.hoursOfOperation.remarks}
            <div class="operating-remarks">
              <ResponsiveCard>
                <dl class="detail-card">
                  <div>
                    <dt>{m.remarks_label()}</dt>
                    <dd>{properties.hoursOfOperation.remarks}</dd>
                  </div>
                </dl>
              </ResponsiveCard>
            </div>
          {/if}
        {/if}
      </section>
    {/if}

    {#if properties.remarks}
      <section>
        <h2>{m.remarks_heading()}</h2>
        <Card>
          <p class="remarks-card">{properties.remarks}</p>
        </Card>
      </section>
    {/if}
  {/if}
</div>

<style>
  .details {
    --content-inset-start: var(--space-5);
    --content-inset-end: var(--space-5);
    box-sizing: border-box;
    width: min(100%, 34rem);
    margin-inline: auto;
    padding: var(--space-4) var(--space-5) var(--space-6);
  }

  .empty-state {
    margin: 0;
    padding: var(--space-5);
    color: var(--color-text-muted);
    font: var(--text-body);
  }

  div.empty-state {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-4);
  }

  .empty-state p {
    margin: 0;
  }

  .summary {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 1px;
    background: var(--color-separator);
  }

  .summary :global(.summary-value) {
    min-width: 0;
    padding: var(--space-3) var(--space-2);
  }

  .summary.without-class {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  section {
    margin-block-start: var(--space-6);
  }

  h2,
  h3,
  h4 {
    margin: 0 var(--space-1) var(--space-2);
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  h3 {
    margin-block-start: var(--space-4);
  }

  h4 {
    letter-spacing: 0;
    text-transform: none;
  }

  .detail-card,
  .country-card,
  .remarks-card {
    margin: 0;
  }

  .detail-card > div {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    min-height: var(--target-min);
    padding-block: var(--space-2);
    padding-inline: calc(var(--space-5) + var(--card-safe-area-start))
      calc(var(--space-5) + var(--card-safe-area-end));
  }

  .detail-card > div + div {
    border-block-start: 1px solid var(--color-separator);
  }

  dt {
    flex: 0 1 auto;
    font: var(--text-row-label);
  }

  dd {
    min-width: 0;
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    overflow-wrap: anywhere;
    text-align: end;
  }

  dd.numeric {
    color: var(--color-value-text);
    font-family: var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  .country-card {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding-block: var(--space-3);
    padding-inline: calc(var(--space-5) + var(--card-safe-area-start))
      calc(var(--space-5) + var(--card-safe-area-end));
    list-style: none;
  }

  .country-card li {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .operating-period + .operating-period,
  .operating-remarks {
    margin-block-start: var(--space-3);
  }

  .remarks-card {
    padding: var(--space-3) var(--space-5);
    color: var(--color-text);
    font: var(--text-body);
  }

  @media (max-width: 22rem) {
    .summary {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
