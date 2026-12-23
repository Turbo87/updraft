<script lang="ts">
  import type { AirspaceLimit, AirspaceProperties } from '#lib/airspace.js';
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { Locale } from '#lib/protocol/generated/Locale.js';

  import { m } from '#lib/paraglide/messages.js';
  import {
    formatAirspaceActivity,
    formatAirspaceDateTime,
    formatAirspaceDays,
    formatLimitConversion,
    formatOfficialLimit,
    formatOperatingTime,
    groupOperatingPeriods,
  } from './airspace-format';

  type Props = {
    properties: AirspaceProperties;
    altitudeUnit: AltitudeUnit;
    /** The QNH in hPa, for the altitude of flight levels. */
    qnh: number;
    locale: Locale;
  };

  let { properties, altitudeUnit, qnh, locale }: Props = $props();

  const hours = $derived(properties.hoursOfOperation);
  /** Whether the activation flag already states that every period is by NOTAM. */
  const allByNotam = $derived(
    properties.byNotam && hours?.operatingHours.every((period) => period.byNotam),
  );
  /** The activation flags that are true. */
  const conditions = $derived(
    [
      properties.onDemand && m.on_demand_label(),
      properties.onRequest && m.on_request_label(),
      properties.byNotam && m.by_notam_label(),
      properties.specialAgreement && m.special_agreement_label(),
      properties.requestCompliance && m.request_compliance_label(),
    ].filter((condition) => typeof condition === 'string'),
  );
</script>

{#snippet limitValue(limit: AirspaceLimit, official = formatOfficialLimit(limit))}
  {let conversion = $derived(formatLimitConversion(limit, altitudeUnit, qnh))}
  <span class="value">
    <span class="numeric">{official}</span>
    {#if conversion}<span class="numeric secondary">{conversion}</span>{/if}
  </span>
{/snippet}

{#snippet secondary(text: string | undefined)}
  {#if text}<span class="secondary">{text}</span>{/if}
{/snippet}

<dl>
  {#if properties.name}
    <div>
      <dt>{m.airspace_name_label()}</dt>
      <dd>{properties.name}</dd>
    </div>
  {/if}
  <div>
    <dt>{m.upper_limit_label()}</dt>
    <dd>
      {@render limitValue(properties.upperLimit)}
      {#if properties.upperLimitMax}
        {@render limitValue(
          properties.upperLimitMax,
          m.airspace_limit_maximum({ limit: formatOfficialLimit(properties.upperLimitMax) }),
        )}
      {/if}
    </dd>
  </div>
  <div>
    <dt>{m.lower_limit_label()}</dt>
    <dd>
      {@render limitValue(properties.lowerLimit)}
      {#if properties.lowerLimitMin}
        {@render limitValue(
          properties.lowerLimitMin,
          m.airspace_limit_minimum({ limit: formatOfficialLimit(properties.lowerLimitMin) }),
        )}
      {/if}
    </dd>
  </div>
  {#if hours}
    <div>
      <dt>{m.operating_hours_label()}</dt>
      <dd>
        {#each groupOperatingPeriods(hours.operatingHours) as { days, period } (period)}
          <span class="value">
            <span>{formatAirspaceDays(days, locale)}</span>
            <span class="numeric">{formatOperatingTime(period)}</span>
          </span>
          {#if period.byNotam && !allByNotam}
            {@render secondary(m.by_notam_label())}
          {/if}
          {#if period.publicHolidaysExcluded}
            {@render secondary(m.public_holidays_excluded_label())}
          {/if}
          {@render secondary(period.remarks)}
        {/each}
        {#if hours.remarks}<span class="secondary hours-remarks">{hours.remarks}</span>{/if}
      </dd>
    </div>
  {/if}
  {#if conditions.length > 0}
    <div>
      <dt>{m.activation_label()}</dt>
      <dd>
        {#each conditions as condition (condition)}<span>{condition}</span>{/each}
      </dd>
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
  <!-- The value 0 means that the source has no activity. -->
  {#if properties.activity}
    <div>
      <dt>{m.activity_label()}</dt>
      <dd>{formatAirspaceActivity(properties.activity, locale)}</dd>
    </div>
  {/if}
  {#if properties.frequencies?.length}
    <div>
      <dt>{m.frequency_label()}</dt>
      <dd>
        {#each properties.frequencies as frequency (frequency)}
          <span class="value">
            <span class="numeric">{frequency.value} MHz</span>
            {#if frequency.name}<span>{frequency.name}</span>{/if}
          </span>
          {@render secondary(frequency.remarks)}
        {/each}
      </dd>
    </div>
  {/if}
  {#if properties.transponderSettings?.length}
    <div>
      <dt>{m.transponder_label()}</dt>
      <dd>
        {#each properties.transponderSettings as setting (setting)}
          <span class="numeric">{setting.code}</span>
          {@render secondary(setting.remarks)}
        {/each}
      </dd>
    </div>
  {/if}
  {#if properties.remarks}
    <div>
      <dt>{m.remarks_label()}</dt>
      <dd>{properties.remarks}</dd>
    </div>
  {/if}
</dl>
<p>{m.airspace_source({ file: properties.sourceName })}</p>

<style>
  dl,
  dd,
  p {
    margin: 0;
  }

  dl > div {
    display: grid;
    grid-template-columns: 6.5rem minmax(0, 1fr);
    align-items: baseline;
    gap: var(--space-2);
    padding-block: var(--space-2);
  }

  dl > div + div {
    border-top: 1px solid var(--color-separator);
  }

  dt {
    color: var(--color-text-muted);
    font: 700 0.75rem / 1.4 var(--font-ui);
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  dd {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font: 500 1.0625rem / 1.35 var(--font-ui);
    overflow-wrap: anywhere;
  }

  .value {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    column-gap: var(--space-2);
  }

  .numeric {
    font-family: var(--font-numeric);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .secondary {
    color: var(--color-text-muted);
    font-size: 0.9375rem;
    font-weight: 500;
  }

  /* The gap separates the remarks of all periods from the notes of the last period. */
  .hours-remarks {
    margin-top: var(--space-2);
  }

  /* The space of the numeric font is too narrow before a parenthesis. */
  .numeric.secondary {
    word-spacing: 0.1em;
  }

  p {
    margin-top: var(--space-3);
    color: var(--color-text-muted);
    font: 400 0.8125rem / 1.3 var(--font-ui);
    overflow-wrap: anywhere;
  }
</style>
