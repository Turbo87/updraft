<!--
@component
The takeoff mass against the maximum takeoff mass, with one color for each group of
parts.
-->

<script lang="ts">
  import type { MassUnit } from '#lib/protocol/generated/MassUnit.js';
  import type { TakeoffMass } from '#lib/protocol/generated/TakeoffMass.js';

  import { barSegments } from '#lib/mass-parts.js';
  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayNumber, massQuantity } from '#lib/quantity.js';

  type Props = {
    takeoffMass: TakeoffMass;
    unit: MassUnit;
  };

  let { takeoffMass, unit }: Props = $props();

  let { items, totalKilograms, max } = $derived(takeoffMass);
  let tooHeavy = $derived(max !== null && totalKilograms > max);

  // The difference uses the displayed numbers, so that the pilot can check it.
  let factor = $derived(massQuantity(unit).factor);
  let total = $derived(Math.round(totalKilograms * factor));
  let displayedMax = $derived(max === null ? null : Math.round(max * factor));
  let difference = $derived(displayedMax === null ? 0 : Math.abs(displayedMax - total));

  function text(value: number): string {
    return `${formatDisplayNumber(value, { min: 0, max: 0 })}\u00a0${unit}`;
  }
</script>

<span class="mass-bar">
  <span class="numbers">
    <span class="total">
      <strong>{formatDisplayNumber(total, { min: 0, max: 0 })}</strong>
      {displayedMax === null ? unit : m.takeoff_mass_max({ mass: text(displayedMax) })}
    </span>
    {#if tooHeavy}
      <span class="state too-heavy">
        <span aria-hidden="true" class="i-mdi-alert"></span>
        {m.takeoff_mass_over({ mass: text(Math.max(1, difference)) })}
      </span>
    {:else if max !== null}
      <span class="state">{m.takeoff_mass_left({ mass: text(difference) })}</span>
    {/if}
  </span>
  <span aria-hidden="true" class="bar">
    {#each barSegments(items) as { color, kilograms } (color)}
      <span
        style:background={color}
        style:width="{(kilograms / Math.max(totalKilograms, max ?? 0)) * 100}%"
      ></span>
    {/each}
  </span>
</span>

<style>
  .mass-bar {
    display: grid;
    gap: var(--space-2);
  }

  /* With large text, the state wraps below the total. */
  .numbers {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-1) var(--space-3);
    font-variant-numeric: tabular-nums;
  }

  .total {
    color: var(--color-text-muted);
    font: 600 1.125rem / 1 var(--font-numeric);
  }

  strong {
    color: var(--color-value-text);
    font: var(--text-value-md);
    line-height: 1;
  }

  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    margin-inline-start: auto;
    font: 700 1.125rem / 1.2 var(--font-ui);
  }

  .too-heavy {
    padding: 0.125rem 0.5rem;
    border-radius: var(--radius-control);
    background: var(--color-danger-surface);
    color: var(--color-danger-text);
  }

  .bar {
    display: flex;
    gap: 2px;
    height: 1rem;
    overflow: hidden;
    border-radius: 0.25rem;
    background: var(--color-control-surface-pressed);
  }
</style>
