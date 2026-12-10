<script lang="ts">
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';
  import type { Locale } from '#lib/protocol/generated/Locale.js';
  import type { InspectedAirspace } from './inspection.svelte';

  import { resolve } from '$app/paths';

  import AirspaceLimits from '#lib/AirspaceLimits.svelte';
  import AirspaceOutline from '#lib/AirspaceOutline.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatAirspaceClass, formatAirspaceType } from '../../../airspaces/[id]/airspace-format';

  /** The ICAO class value of an airspace without a class. */
  const UNCLASSIFIED = 8;

  type Props = {
    airspace: InspectedAirspace;
    /** The selected position, which the outline icon marks. */
    position: LatLon;
    altitudeUnit: AltitudeUnit;
    locale: Locale;
  };

  let { airspace, position, altitudeUnit, locale }: Props = $props();

  const properties = $derived(airspace.properties);
  const frequency = $derived(
    properties.frequencies?.find((frequency) => frequency.primary) ?? properties.frequencies?.[0],
  );
  const detail = $derived(
    [
      formatAirspaceType(properties.type, locale),
      properties.icaoClass !== UNCLASSIFIED && formatAirspaceClass(properties.icaoClass, locale),
      frequency && `${frequency.value} MHz`,
    ]
      .filter(Boolean)
      .join(' · '),
  );
</script>

<a href={resolve('/airspaces/[id]', { id: properties.id })}>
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
    <span class="detail">{detail}</span>
  </span>
  <AirspaceLimits upper={properties.upperLimit} lower={properties.lowerLimit} {altitudeUnit} />
</a>

<style>
  a {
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
  .detail {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name {
    font: var(--text-row-label);
  }

  .detail {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }
</style>
