<!--
@component
The amount in one tank, with a bar and with a button on each side for small
corrections. A hold on a button keeps changing the amount.
-->

<script lang="ts">
  import type { VolumeUnit } from '#lib/protocol/generated/VolumeUnit.js';

  import { m } from '#lib/paraglide/messages.js';
  import { pressAndHold } from '#lib/press-and-hold.js';
  import { formatDisplayNumber } from '#lib/quantity.js';
  import { SelectedValue } from '#lib/selected-value.svelte.js';
  import {
    formatCapacity,
    formatTankVolume,
    stepTankVolume,
    tankVolumeStep,
  } from '#lib/tank-volume.js';
  import TankBar from './TankBar.svelte';

  type Tank = {
    name: string;
    capacityLiters: number;
    liters: number;
  };

  type Props = {
    tank: Tank;
    unit: VolumeUnit;
    contents?: 'water' | 'fuel';
    /** Sets the amount in the tank. Rejects if the change failed. */
    setLiters: (liters: number) => Promise<void>;
  };

  let { tank, unit, contents = 'water', setLiters }: Props = $props();

  const amount = new SelectedValue(
    () => tank.liters,
    (liters) => setLiters(liters),
  );
  const step = $derived(tankVolumeStep(tank.capacityLiters, unit));
  const stepLabel = $derived({
    name: tank.name,
    step: `${formatDisplayNumber(step, { min: 0, max: 1 })} ${unit}`,
  });

  function change(step: number) {
    void amount.select(stepTankVolume(amount.shown, step, tank.capacityLiters, unit));
  }
</script>

<div class="row">
  <button
    type="button"
    aria-label={m.value_decrease(stepLabel)}
    disabled={amount.shown <= 0}
    {@attach pressAndHold(() => change(-step))}
  >
    <span aria-hidden="true" class="i-mdi-minus-thick"></span>
  </button>
  <div class="bar">
    <TankBar
      label={tank.name}
      liters={amount.shown}
      capacityLiters={tank.capacityLiters}
      {unit}
      {contents}
      onChange={(liters) => void amount.select(liters)}
    >
      <div class="text">
        <span class="name">{tank.name}</span>
        <span class="value">
          <strong>{formatTankVolume(amount.shown, tank.capacityLiters, unit)}</strong>
          <small>/ {formatCapacity(tank.capacityLiters, unit)} {unit}</small>
        </span>
      </div>
    </TankBar>
  </div>
  <button
    type="button"
    aria-label={m.value_increase(stepLabel)}
    disabled={amount.shown >= tank.capacityLiters}
    {@attach pressAndHold(() => change(step))}
  >
    <span aria-hidden="true" class="i-mdi-plus-thick"></span>
  </button>
</div>
{#if amount.failed}<p role="alert">
    {contents === 'fuel' ? m.fuel_save_failed() : m.water_save_failed()}
  </p>{/if}

<style>
  .row {
    display: flex;
    gap: var(--space-2);
  }

  .bar {
    flex: 1;
    min-width: 0;
  }

  /* With large text or a long name, the amount wraps below the name. */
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
    /* A hold must not select text or open a menu. */
    user-select: none;
    -webkit-touch-callout: none;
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
