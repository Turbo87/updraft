<script lang="ts">
  import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
  import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
  import type { Locale } from '#lib/protocol/generated/Locale.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { RetainedTraffic } from './inspection.svelte';

  import { resolve } from '$app/paths';

  import { trafficClimb } from '#lib/map/traffic.js';
  import { m } from '#lib/paraglide/messages.js';
  import TrafficSymbol from '#lib/TrafficSymbol.svelte';
  import { convertAltitude, convertVerticalSpeed } from '#lib/units.js';
  import { formatTrafficName, formatTrafficType } from './nearby-traffic';

  type Props = {
    traffic: RetainedTraffic;
    /** The ownship for the relative altitude. `null` without a GPS position. */
    ownship: GpsInstruments | null;
    units: UnitSettings;
    climbAverageMethod: ClimbAverageMethod;
    locale: Locale;
  };

  let { traffic, ownship, units, climbAverageMethod, locale }: Props = $props();

  const target = $derived(traffic.target);
  const stale = $derived(!traffic.available || (target?.stale ?? false));
  const detail = $derived(
    [
      target?.broadcastIdentity?.pilotName || target?.flarmnet?.pilotName,
      target &&
        (target.broadcastIdentity?.aircraftType ||
          target.flarmnet?.planeType ||
          formatTrafficType(target.trafficType, locale)),
      !traffic.available && m.unavailable_value(),
    ]
      .filter(Boolean)
      .join(' · '),
  );
  const altitude = $derived(target?.altitudeMslMeters ?? null);
  const mslAltitude = $derived(
    altitude === null
      ? null
      : `${Math.round(convertAltitude(altitude, units.altitude))} ${units.altitude} MSL`,
  );
  const relativeAltitude = $derived.by(() => {
    if (altitude === null || ownship?.altitudeMeters == null) return null;
    let height = Math.round(convertAltitude(altitude - ownship.altitudeMeters, units.altitude));
    return signed(height.toFixed(0), height);
  });
  /** The average climb, only for an available target that can climb in thermals. */
  const climb = $derived.by(() => {
    let climb = target && traffic.available ? trafficClimb(target, climbAverageMethod) : null;
    if (climb === null) return null;
    let value = convertVerticalSpeed(climb, units.verticalSpeed);
    let text = signed(value.toFixed(units.verticalSpeed === 'ft/min' ? 0 : 1), value);
    return { text, trend: text.startsWith('+') ? 'climb' : text.startsWith('−') ? 'sink' : null };
  });

  /** Adds a sign to a formatted value. A value that rounds to zero has no sign. */
  function signed(text: string, value: number): string {
    if (Number(text) === 0) return text.replace('-', '');
    return value > 0 ? `+${text}` : `−${text.replace('-', '')}`;
  }
</script>

<a href={resolve('/traffic/[id]', { id: traffic.id })} class:stale>
  <span class="lead">
    <TrafficSymbol
      --traffic-symbol-size="2.5rem"
      alarmLevel={target?.alarmLevel}
      {stale}
      trackDegrees={target?.trackDegrees}
      trafficType={target?.trafficType ?? 'unknown'}
    />
  </span>
  <span class="text">
    <span class="name">{formatTrafficName(traffic.id, target)}</span>
    <span class="detail">{detail}</span>
  </span>
  {#if altitude !== null}
    <span class="values">
      {#if climb !== null}
        <span class={['value', climb.trend]}>{climb.text}<small>{units.verticalSpeed}</small></span>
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

  .climb {
    color: var(--color-success-text);
  }

  .sink {
    color: var(--color-error-text);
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
