<script lang="ts">
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { Vne } from '#lib/protocol/generated/Vne.js';
  import type { VneLimit } from '#lib/protocol/generated/VneLimit.js';

  import { m } from '#lib/paraglide/messages.js';
  import { altitudeQuantity, formatDisplayQuantity, speedQuantity } from '#lib/quantity.js';
  import { vneTableAltitudes } from './vne-altitudes.js';

  type Props = {
    vne: Vne;
    units: UnitSettings;
    calculateVneTable: (vne: Vne, altitudesMeters: number[]) => Promise<VneLimit[]>;
  };

  let { vne, units, calculateVneTable }: Props = $props();

  /** The last answer from the core. The previous values stay until the core answers. */
  let calculated = $state.raw<VneLimit[]>([]);

  let calculates = $derived(vne.table.length === 0);
  let altitude = $derived(altitudeQuantity(units.altitude));
  let speed = $derived(speedQuantity(units.speed));

  $effect(() => {
    if (!calculates) return;
    let current = true;
    calculateVneTable(vne, vneTableAltitudes(units.altitude)).then(
      (limits) => {
        if (current) calculated = limits;
      },
      (error: unknown) => console.error('Could not calculate VNE for the altitudes', error),
    );
    return () => (current = false);
  });

  /** A calculated speed has no decimals, as in a flight manual. */
  function speedText(metersPerSecond: number): string {
    let number = calculates
      ? Math.round(metersPerSecond * speed.factor)
      : formatDisplayQuantity(metersPerSecond, speed);
    return `${number}\u00a0${speed.unit}`;
  }
</script>

<!-- The never-exceed speeds above the altitude of the constant speed. -->
{#if !calculates || calculated.length > 0}
  <div class="vne-table">
    <dl>
      {#each calculates ? calculated : vne.table as limit (limit.altitudeMeters)}
        <div>
          <dt>{formatDisplayQuantity(limit.altitudeMeters, altitude)}&nbsp;{altitude.unit}</dt>
          <dd>{speedText(limit.speedMetersPerSecond)}</dd>
        </div>
      {/each}
    </dl>
    {#if calculates}<p>{m.vne_calculated_hint()}</p>{/if}
  </div>
{/if}

<style>
  .vne-table {
    display: grid;
    gap: var(--space-2);
  }

  /* The altitudes increase from the top to the bottom of each column. */
  dl {
    columns: 8.5rem 2;
    column-gap: var(--space-6);
    margin: 0;
    font: var(--text-row-value);
    font-variant-numeric: tabular-nums;
  }

  dl div {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
    padding-block: var(--space-1);
    break-inside: avoid;
  }

  dt,
  p {
    color: var(--color-text-muted);
  }

  dd,
  p {
    margin: 0;
  }

  p {
    font: var(--text-row-detail);
  }
</style>
