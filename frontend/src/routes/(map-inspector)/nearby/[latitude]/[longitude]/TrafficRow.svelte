<script lang="ts">
  import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
  import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
  import type { Locale } from '#lib/protocol/generated/Locale.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import type { RetainedTraffic } from './inspection.svelte';

  import { resolve } from '$app/paths';

  import { trafficClimb, trafficClimbColor } from '#lib/map/traffic.js';
  import { formatSigned } from '#lib/quantity.js';
  import TrafficSymbol from '#lib/TrafficSymbol.svelte';
  import { convertAltitude, convertVerticalSpeed } from '#lib/units.js';
  import { PositionAge } from '../../../traffic/[id]/position-age.svelte';
  import TrafficReceiver from '../../../traffic/[id]/TrafficReceiver.svelte';
  import { trafficNames } from './nearby-traffic';

  type Props = {
    traffic: RetainedTraffic;
    /** The store that the target of `traffic` comes from. */
    trafficStore: TrafficStore;
    /** The ownship for the relative altitude. `null` without a GPS position. */
    ownship: GpsInstruments | null;
    units: UnitSettings;
    climbAverageMethod: ClimbAverageMethod;
    locale: Locale;
  };

  let { traffic, trafficStore, ownship, units, climbAverageMethod, locale }: Props = $props();

  const target = $derived(traffic.target);
  const stale = $derived(!traffic.available || target.stale);
  const positionAge = new PositionAge({ traffic: () => trafficStore, target: () => target });
  /** The core does not mark an unavailable target as old, so this uses the age. */
  const old = $derived(positionAge.seconds >= 60);
  const [title, ...otherNames] = $derived(trafficNames(target, locale));
  const name = $derived.by(() => {
    let { competitionId, registration } = target.identity;
    return [competitionId ?? registration, title].filter(Boolean).join(' · ');
  });
  const altitude = $derived(target.altitudeMslMeters);
  const mslAltitude = $derived(
    altitude === null
      ? null
      : `${Math.round(convertAltitude(altitude, units.altitude))} ${units.altitude}`,
  );
  const relativeAltitude = $derived.by(() => {
    if (altitude === null || ownship?.altitudeMeters == null) return null;
    return formatSigned(convertAltitude(altitude - ownship.altitudeMeters, units.altitude));
  });
  /** The average climb, only for an available target that can climb in thermals. */
  const climb = $derived.by(() => {
    let climb = traffic.available ? trafficClimb(target, climbAverageMethod) : null;
    if (climb === null) return null;
    let value = convertVerticalSpeed(climb, units.verticalSpeed);
    let text = formatSigned(value, units.verticalSpeed === 'ft/min' ? 0 : 1);
    return { text, color: trafficClimbColor(climb) };
  });
</script>

<a href={resolve('/(map-inspector)/traffic/[id]', { id: traffic.id })} class={{ stale }}>
  <span class="lead">
    <TrafficSymbol
      --traffic-symbol-size="2.5rem"
      alarmLevel={stale ? 'none' : target.alarmLevel}
      {stale}
      trackDegrees={target.trackDegrees}
      trafficType={target.trafficType}
    />
  </span>
  <span class="text">
    <span class="name">{name}</span>
    <span class="detail">
      {#if otherNames.length > 0}
        <span class="names">{otherNames.join(' · ')}</span>
      {/if}
      {#if !old}{@render receiver()}{/if}
    </span>
  </span>
  {#if old}
    <span class="values">{@render receiver()}</span>
  {:else if altitude !== null}
    <span class="values">
      {#if climb !== null}
        <span class="value" style:color={climb.color}>
          {climb.text}<small>{units.verticalSpeed}</small>
        </span>
        <span class="sub">
          {relativeAltitude === null ? mslAltitude : `${relativeAltitude} ${units.altitude}`}
        </span>
      {:else}
        {#if relativeAltitude !== null}
          <span class="value">{relativeAltitude}<small>{units.altitude}</small></span>
        {/if}
        <span class="sub">{mslAltitude}</span>
      {/if}
    </span>
  {/if}
</a>

{#snippet receiver()}
  <TrafficReceiver ageSeconds={positionAge.seconds} source={target.source} {stale} {locale} />
{/snippet}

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
  }

  .text {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-width: 0;
  }

  .name,
  .names {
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
    /* Keeps the empty line of an old target without other names. */
    min-height: 1lh;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .values {
    display: flex;
    flex: 0 0 auto;
    flex-direction: column;
    align-items: flex-end;
    font-variant-numeric: tabular-nums;
  }

  .value {
    font: var(--text-value-sm);
  }

  .value small {
    margin-inline-start: 2px;
    color: var(--color-text-muted);
    font-size: 0.8125rem;
  }

  .sub {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    font-family: var(--font-numeric);
  }

  .stale,
  .stale .detail,
  .stale .sub {
    color: var(--color-value-stale);
  }
</style>
