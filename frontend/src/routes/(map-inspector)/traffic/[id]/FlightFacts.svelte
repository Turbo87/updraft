<!--
@component
The scored distance, the average speed, and the takeoff of the flight of today from WeGlide, in one
row with the height `--flight-facts-height`.

A distance of zero is hidden with its average speed, because WeGlide has not scored the flight yet.
-->

<script lang="ts">
  import type { WeglideFlight } from '#lib/client/index.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { convertSpeed, formatDistance } from '#lib/units.js';

  type Props = {
    flight: WeglideFlight;
    units: UnitSettings;
  };

  let { flight, units }: Props = $props();

  const { airfield, distanceMeters, averageSpeedMetersPerSecond } = $derived(flight);
  /** Whether WeGlide has scored the flight. */
  const scored = $derived(distanceMeters > 0);
  /** Whether the name needs two lines with a smaller text next to the other facts. */
  const longName = $derived(scored && airfield !== null && airfield.length > 12);
  const takeoff = $derived(
    new Intl.DateTimeFormat(getLocale(), { timeStyle: 'short' }).format(
      flight.takeoffUnixMilliseconds,
    ),
  );
</script>

<div class="container">
  <dl>
    {#if scored}
      <div>
        <dt>{m.flight_distance_label()}</dt>
        <dd>
          {formatDistance(distanceMeters, units.distance)}
          <span class="unit">{units.distance}</span>
        </dd>
      </div>
      <div>
        <dt>{m.flight_average_label()}</dt>
        <dd>
          {convertSpeed(averageSpeedMetersPerSecond, units.speed).toFixed(0)}
          <span class="unit">{units.speed}</span>
        </dd>
      </div>
    {/if}
    <div class="takeoff">
      {#if airfield}
        <dt>{m.flights_takeoff()} <span class="time">{takeoff}</span></dt>
        <dd class={['airfield', { long: longName }]}>{airfield}</dd>
      {:else}
        <dt>{m.flights_takeoff()}</dt>
        <dd>{takeoff}</dd>
      {/if}
    </div>
  </dl>
</div>

<style>
  .container {
    container-type: inline-size;
  }

  dl {
    display: flex;
    gap: 2px;
    height: var(--flight-facts-height);
    margin: 0;
    overflow: hidden;
    border-radius: var(--radius-card);
  }

  dl > div {
    flex: 1 1 0;
    box-sizing: border-box;
    min-width: 0;
    padding: 0.375rem 0.375rem 0.375rem var(--space-3);
    background: var(--color-control-surface-raised);
  }

  dl > .takeoff {
    flex-grow: 1.45;
  }

  /* The texts become smaller on a narrow sheet, so that all facts keep one row. */
  dt {
    overflow: hidden;
    color: var(--color-normal-text);
    font: 700 0.75rem / 1.3 var(--font-ui);
    font-size: min(0.75rem, 3.34cqi);
    letter-spacing: 0.03em;
    text-overflow: ellipsis;
    text-transform: uppercase;
    white-space: nowrap;
  }

  .time {
    font-variant-numeric: tabular-nums;
  }

  dd {
    margin: 0;
    overflow: hidden;
    color: var(--color-value-text);
    font: var(--text-value-sm);
    font-size: min(1.4375rem, 6cqi);
    font-variant-numeric: tabular-nums;
    line-height: 1.625rem;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .unit {
    color: var(--color-normal-text);
    font-size: 0.65em;
    font-weight: 600;
  }

  .airfield {
    font: 600 1.0625rem / 1.625rem var(--font-ui);
    font-size: min(1.0625rem, 4.75cqi);
  }

  .long {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    /* The first size is for browsers without container query units. */
    font-size: 0.875rem;
    font-size: min(0.875rem, 3.9cqi);
    line-height: 1.07;
    white-space: normal;
  }
</style>
