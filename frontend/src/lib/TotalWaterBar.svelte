<!--
@component
The water in all tanks together, with a bar that changes the total. A change keeps
the ratio between the tanks.
-->

<script lang="ts">
  import type { PublishedTankWater } from '#lib/protocol/generated/PublishedTankWater.js';
  import type { VolumeUnit } from '#lib/protocol/generated/VolumeUnit.js';

  import { m } from '#lib/paraglide/messages.js';
  import { SelectedValue } from '#lib/selected-value.svelte.js';
  import { formatCapacity, formatTankVolume } from '#lib/tank-volume.js';
  import TankBar from './TankBar.svelte';

  type Props = {
    /** The water in each tank, at least one. */
    tanks: PublishedTankWater[];
    unit: VolumeUnit;
    /**
     * Sets the water in all tanks together, in liters. `start` has the liters in each
     * tank by its name and gives the ratio between the tanks. Rejects if the change
     * failed.
     */
    setWater: (total: number, start: Record<string, number>) => Promise<void>;
  };

  let { tanks, unit, setWater }: Props = $props();

  const capacity = $derived(tanks.reduce((total, tank) => total + tank.capacityLiters, 0));
  /** The liters in each tank at the start of the current drag. */
  let waterAtStart: Record<string, number> = {};
  const water = new SelectedValue(
    () => tanks.reduce((total, tank) => total + tank.liters, 0),
    (total) => setWater(total, waterAtStart),
  );

  function startWaterChange() {
    waterAtStart = Object.fromEntries(tanks.map(({ name, liters }) => [name, liters]));
  }
</script>

<TankBar
  label={m.water_label()}
  liters={water.shown}
  capacityLiters={capacity}
  {unit}
  onStart={startWaterChange}
  onChange={(liters) => void water.select(liters)}
>
  <div class="water">
    <span class="name">{m.water_label()}</span>
    <span class="value">
      <strong>{formatTankVolume(water.shown, capacity, unit)}</strong>
      <small>/ {formatCapacity(capacity, unit)} {unit}</small>
    </span>
  </div>
</TankBar>
{#if water.failed}<p role="alert">{m.water_save_failed()}</p>{/if}

<style>
  /* With large text, the water wraps below the name. */
  .water {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    min-height: 3.5rem;
    padding-inline: var(--space-4);
  }

  .name {
    font: 700 1.0625rem / 1.1 var(--font-ui);
  }

  .value {
    margin-inline-start: auto;
    white-space: nowrap;
  }

  strong {
    font: 700 2rem / 1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  small {
    color: var(--color-text-muted);
    font: 600 1.125rem / 1 var(--font-numeric);
  }

  p {
    margin: 0;
    color: var(--color-error-text);
    font: var(--text-caption);
  }

  /* The layout of a phone in landscape has little height. */
  @media (orientation: landscape) and (max-height: 36rem) {
    .water {
      min-height: 3rem;
    }
  }
</style>
