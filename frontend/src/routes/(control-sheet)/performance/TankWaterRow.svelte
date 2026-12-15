<!--
@component
The water in one tank, with a bar and with a button on each side for small
corrections.
-->

<script lang="ts">
  import type { PublishedTankWater } from '#lib/protocol/generated/PublishedTankWater.js';
  import type { VolumeUnit } from '#lib/protocol/generated/VolumeUnit.js';

  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayNumber } from '#lib/quantity.js';
  import { SelectedValue } from '#lib/selected-value.svelte.js';
  import { formatCapacity, formatWater, stepWater, waterStep } from '#lib/water.js';
  import WaterBar from './WaterBar.svelte';

  type Props = {
    tank: PublishedTankWater;
    unit: VolumeUnit;
    /** Sets the water in the tank. Rejects if the change failed. */
    setLiters: (liters: number) => Promise<void>;
  };

  let { tank, unit, setLiters }: Props = $props();

  const water = new SelectedValue(
    () => tank.liters,
    (liters) => setLiters(liters),
  );
  const step = $derived(waterStep(tank.capacityLiters, unit));
  const stepLabel = $derived({
    name: tank.name,
    step: `${formatDisplayNumber(step, { min: 0, max: 1 })} ${unit}`,
  });

  function change(step: number) {
    void water.select(stepWater(water.shown, step, tank.capacityLiters, unit));
  }
</script>

<div class="row">
  <button
    type="button"
    aria-label={m.value_decrease(stepLabel)}
    disabled={water.shown <= 0}
    onclick={() => change(-step)}
  >
    <span aria-hidden="true" class="i-mdi-minus-thick"></span>
  </button>
  <div class="bar">
    <WaterBar
      label={tank.name}
      liters={water.shown}
      capacityLiters={tank.capacityLiters}
      {unit}
      onChange={(liters) => void water.select(liters)}
    >
      <div class="text">
        <span class="name">{tank.name}</span>
        <span class="value">
          <strong>{formatWater(water.shown, tank.capacityLiters, unit)}</strong>
          <small>/ {formatCapacity(tank.capacityLiters, unit)} {unit}</small>
        </span>
      </div>
    </WaterBar>
  </div>
  <button
    type="button"
    aria-label={m.value_increase(stepLabel)}
    disabled={water.shown >= tank.capacityLiters}
    onclick={() => change(step)}
  >
    <span aria-hidden="true" class="i-mdi-plus-thick"></span>
  </button>
</div>
{#if water.failed}<p role="alert">{m.water_save_failed()}</p>{/if}

<style>
  .row {
    display: flex;
    gap: var(--space-2);
  }

  .bar {
    flex: 1;
    min-width: 0;
  }

  /* With large text or a long name, the water wraps below the name. */
  .text {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    column-gap: var(--space-2);
    min-height: 3.25rem;
    padding-inline: var(--space-3);
    font: var(--text-row-label);
  }

  .name {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .value {
    margin-inline-start: auto;
    white-space: nowrap;
  }

  strong {
    font: 700 1.25rem / 1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  small {
    color: var(--color-text-muted);
    font: 600 1rem / 1 var(--font-numeric);
  }

  button {
    display: grid;
    /* With large text, the bar needs the space. */
    flex: 0 0 min(3.25rem, 20%);
    place-items: center;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: var(--color-control-surface-raised);
    color: var(--color-text);
    font-size: 1.25rem;
    cursor: pointer;
    /* Fast taps must not zoom the page. */
    touch-action: manipulation;
  }

  button:active:not(:disabled) {
    background: var(--color-action-secondary-surface-pressed);
  }

  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  button:disabled {
    cursor: not-allowed;
  }

  button:disabled span {
    opacity: 0.35;
  }

  p {
    margin: var(--space-2) 0 0;
    color: var(--color-error-text);
    font: var(--text-caption);
  }
</style>
