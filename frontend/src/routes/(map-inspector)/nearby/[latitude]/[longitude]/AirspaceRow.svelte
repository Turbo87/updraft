<script lang="ts">
  import type { WarningLevel } from '#lib/airspace-warning.js';
  import type { AirspaceFeature } from '#lib/airspace.js';
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';
  import type { Locale } from '#lib/protocol/generated/Locale.js';

  import { resolve } from '$app/paths';

  import { WARNING_LABELS } from '#lib/airspace-warning.js';
  import { findPrimary } from '#lib/airspace.js';
  import AirspaceClassBadge from '#lib/AirspaceClassBadge.svelte';
  import AirspaceLimits from '#lib/AirspaceLimits.svelte';
  import AirspaceOutline from '#lib/AirspaceOutline.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatAirspaceType } from '../../../airspaces/[id]/airspace-format';

  type Props = {
    airspace: AirspaceFeature;
    /** The selected position, which the outline icon marks. */
    position: LatLon;
    altitudeUnit: AltitudeUnit;
    locale: Locale;
    /** The warning level, which colors the left edge. Without a level, the edge has no color. */
    warning?: WarningLevel;
  };

  let { airspace, position, altitudeUnit, locale, warning }: Props = $props();

  const properties = $derived(airspace.properties);
  const frequency = $derived(findPrimary(properties.frequencies));
  const detail = $derived(
    [formatAirspaceType(properties.type, locale), frequency && `${frequency.value} MHz`]
      .filter(Boolean)
      .join(' · '),
  );
</script>

<a href={resolve('/(map-inspector)/airspaces/[id]', { id: properties.id })} data-warning={warning}>
  {#if warning}<span class="sr-only">{WARNING_LABELS[warning]()}</span>{/if}
  <span class="lead">
    <AirspaceOutline
      geometry={airspace.geometry}
      type={properties.type}
      icaoClass={properties.icaoClass}
      {position}
    />
  </span>
  <span class="text">
    <span class="name">{properties.name || m.unnamed_airspace()}</span>
    <span class="detail">
      <AirspaceClassBadge icaoClass={properties.icaoClass} {locale} />
      <span class="detail-text">{detail}</span>
    </span>
  </span>
  <AirspaceLimits upper={properties.upperLimit} lower={properties.lowerLimit} {altitudeUnit} />
</a>

<style>
  a {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-4);
    color: var(--color-text);
    text-decoration: none;
  }

  a:active {
    background: var(--color-control-surface-pressed);
  }

  a:focus-visible {
    outline-offset: -2px;
  }

  [data-warning]::before {
    position: absolute;
    inset-block: 0;
    inset-inline-start: 0;
    width: 6px;
    background: var(--edge-color);
    content: '';
  }

  [data-warning='inside'] {
    --edge-color: var(--color-warning-inside-surface);
  }

  [data-warning='near'] {
    --edge-color: var(--color-warning-near-surface);
  }

  [data-warning='approaching'] {
    --edge-color: var(--color-warning-approaching-surface);
  }

  .lead {
    display: flex;
    flex: 0 0 2rem;
    justify-content: center;
    --airspace-outline-size: 2rem;
  }

  .text {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-width: 0;
  }

  .name,
  .detail-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name {
    font: var(--text-row-label);
  }

  .detail {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    /* Keeps the full line height, because `text-box` trims the text to its cap height. */
    min-height: 1lh;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .detail-text {
    min-width: 0;
    /* Does not cut off descenders, which `text-box` leaves outside the box. */
    overflow: clip visible;
    text-box: trim-both cap alphabetic;
  }
</style>
