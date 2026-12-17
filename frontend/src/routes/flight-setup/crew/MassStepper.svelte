<!--
@component
A mass with a button on each side. The pilot can also type the mass.
-->

<script lang="ts">
  import type { MassUnit } from '#lib/protocol/generated/MassUnit.js';

  import { selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import {
    formatDisplayQuantity,
    formatQuantity,
    massQuantity,
    parseQuantity,
  } from '#lib/quantity.js';
  import SavedTextField from '#lib/SavedTextField.svelte';
  import { SelectedValue } from '#lib/selected-value.svelte.js';

  type Props = {
    label: string;
    detail?: string;
    kilograms: number;
    unit: MassUnit;
    /** Permits a mass of zero. An empty field is then zero. */
    allowZero?: boolean;
    /** Saves the mass in kilograms. Rejects if the change failed. */
    onChange: (kilograms: number) => Promise<void>;
  };

  let { label, detail, kilograms, unit, allowZero = false, onChange }: Props = $props();

  /** The change for one tap in the display unit. */
  const STEPS = { kg: 1, lb: 2 };

  const mass = new SelectedValue(
    () => kilograms,
    (kilograms) => onChange(kilograms),
  );
  let quantity = $derived(massQuantity(unit));
  let step = $derived(STEPS[unit]);
  /** The lowest mass that the buttons select, in the display unit. */
  let min = $derived(allowZero ? 0 : step);
  let stepLabel = $derived({ name: label, step: `${step} ${unit}` });

  /** Counts from the displayed number, so that the steps stay on round numbers. */
  function change(step: number): void {
    let shown = Number(formatQuantity(mass.shown, quantity));
    void mass.select(Math.max(min, shown + step) / quantity.factor);
  }

  function validate(text: string): string | undefined {
    let value = parseQuantity(text, quantity) ?? -1;
    if (allowZero) return value >= 0 ? undefined : m.baggage_invalid();
    return value > 0 ? undefined : m.mass_too_low();
  }
</script>

<div class="row">
  <span class="label">
    {label}
    {#if detail}<small>{detail}</small>{/if}
  </span>
  <div class="controls">
    <button
      type="button"
      aria-label={m.value_decrease(stepLabel)}
      disabled={mass.shown * quantity.factor <= min}
      onclick={() => change(-step)}
    >
      <span aria-hidden="true" class="i-mdi-minus-thick"></span>
    </button>
    <div class="field">
      <SavedTextField
        {label}
        labelHidden
        {unit}
        inputmode="decimal"
        value={formatDisplayQuantity(mass.shown, quantity)}
        normalize={(text) => text.trim() || (allowZero ? '0' : '')}
        {validate}
        onfocus={selectText}
        onSave={(text) => mass.select(parseQuantity(text, quantity) ?? 0)}
      />
    </div>
    <button type="button" aria-label={m.value_increase(stepLabel)} onclick={() => change(step)}>
      <span aria-hidden="true" class="i-mdi-plus-thick"></span>
    </button>
  </div>
  {#if mass.failed}<p role="alert">{m.change_failed()}</p>{/if}
</div>

<style>
  /* With large text, the controls wrap below the label. */
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-5);
  }

  .label {
    flex: 1 1 5.5rem;
    min-width: 0;
    font: var(--text-row-label);
  }

  small {
    display: block;
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  .controls {
    display: flex;
    flex: 0 1 auto;
    align-items: flex-start;
    gap: var(--space-2);
    margin-inline-start: auto;
  }

  .field {
    /* Without a width, older WebViews use the wide default size of the input to wrap the row. */
    width: 6.25rem;
    min-width: 0;
  }

  .field :global(input) {
    text-align: end;
  }

  button {
    display: grid;
    flex: 0 0 auto;
    place-items: center;
    width: var(--target-min);
    height: var(--target-min);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: var(--color-action-secondary-surface);
    color: var(--color-action-secondary-text);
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
    flex: 1 0 100%;
    margin: 0;
    color: var(--color-error-text);
    font: var(--text-caption);
  }
</style>
