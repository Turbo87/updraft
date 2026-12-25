<!--
@component
The values of a traffic target in two columns. An unknown value has no cell.
-->

<script lang="ts">
  import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
  import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { trafficClimb } from '#lib/map/traffic.js';
  import { m } from '#lib/paraglide/messages.js';
  import { formatClimb } from '#lib/quantity.js';
  import { convertSpeed, formatAltitude } from '#lib/units.js';

  type Props = {
    target: PublishedTrafficTarget;
    /** The terrain below the target in meters MSL, or `null` if it is not known. */
    terrainElevation: number | null;
    /** Whether the target is stale or left the traffic. */
    stale: boolean;
    /** Whether the labels say that the values are the last ones. */
    old: boolean;
    units: UnitSettings;
    climbAverageMethod: ClimbAverageMethod;
  };

  let { target, terrainElevation, stale, old, units, climbAverageMethod }: Props = $props();

  type Value = { label: string; text: string; unit: string };

  const altitude = $derived.by((): Value | undefined => {
    let { altitudeMslMeters } = target;
    if (altitudeMslMeters === null) return undefined;
    return {
      label: old ? m.last_altitude_label() : m.altitude_label(),
      text: formatAltitude(altitudeMslMeters, units.altitude),
      unit: `${units.altitude} MSL`,
    };
  });

  const heightAboveGround = $derived.by((): Value | undefined => {
    let { altitudeMslMeters } = target;
    if (altitudeMslMeters === null || terrainElevation === null) return undefined;
    return {
      label: old ? m.last_height_above_ground_label() : m.height_above_ground_label(),
      text: formatAltitude(altitudeMslMeters - terrainElevation, units.altitude),
      unit: units.altitude,
    };
  });

  const climb = $derived.by((): Value | undefined => {
    let climb = stale ? null : trafficClimb(target, climbAverageMethod);
    if (climb === null) return undefined;
    let text = formatClimb(climb, units.verticalSpeed);
    return { label: m.climb_label(), text, unit: units.verticalSpeed };
  });

  const groundSpeed = $derived.by((): Value | undefined => {
    let speed = stale ? null : target.groundSpeedMetersPerSecond;
    if (speed === null) return undefined;
    let text = convertSpeed(speed, units.speed).toFixed(0);
    return { label: m.ground_speed_label(), text, unit: units.speed };
  });

  const values = $derived(
    [altitude, heightAboveGround, climb, groundSpeed].filter((value) => value !== undefined),
  );
</script>

{#if values.length > 0}
  <dl class={{ stale }}>
    {#each values as { label, text, unit } (label)}
      <div>
        <dt>{label}</dt>
        <dd>{text} <span class="unit">{unit}</span></dd>
      </div>
    {/each}
  </dl>
{/if}

<style>
  dl {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 2px;
    margin: 0;
    overflow: hidden;
    border-radius: var(--radius-card);
  }

  div {
    padding: 0.375rem var(--space-3);
    background: var(--color-control-surface-raised);
  }

  /* A single value at the end fills the row. */
  div:last-child:nth-child(odd) {
    grid-column: 1 / -1;
  }

  dt {
    overflow: hidden;
    color: var(--color-normal-text);
    font: 700 0.75rem / 1.3 var(--font-ui);
    letter-spacing: 0.03em;
    text-overflow: ellipsis;
    text-transform: uppercase;
    white-space: nowrap;
  }

  dd {
    margin: 0;
    color: var(--color-value-text);
    font: var(--text-value-sm);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .unit {
    color: var(--color-normal-text);
    font-size: 0.65em;
    font-weight: 600;
  }

  .stale dd,
  .stale .unit {
    color: var(--color-value-stale);
  }
</style>
