<!--
@component
A row with a text field for a limit of the start or the finish. An empty field means that there is none.
-->

<script lang="ts">
  import type { Quantity } from '#lib/quantity.js';

  import { selectText } from '#lib/field-focus.js';
  import { formatDisplayQuantity, parseQuantity } from '#lib/quantity.js';
  import SavedTextField from '#lib/SavedTextField.svelte';

  type Props = {
    label: string;
    /** The reference of the value, such as `above MSL`. */
    detail: string;
    /** The limit in SI units, or `undefined` without one. */
    value: number | undefined;
    quantity: Quantity;
    /** The highest value that the core accepts, in SI units. The lowest one is 0. */
    max: number;
    /**
     * Returns the error for a value that is not a number from 0 to `max`. The error has `max` as a whole number in
     * the unit of `quantity`.
     */
    invalid: (inputs: { max: string; unit: string }) => string;
    /** Receives the new limit in SI units, or `null` for none. */
    onChange: (value: number | null) => void;
    /** Runs when the pilot starts to type. */
    onFocus: () => void;
  };

  let { label, detail, value, quantity, max, invalid, onChange, onFocus }: Props = $props();

  const { unit } = $derived(quantity);

  function format(value: number): string {
    return formatDisplayQuantity(value, quantity);
  }

  /** Returns a number in the form of the shown value, so that an equal number is no change. */
  function normalize(text: string): string {
    let typed = parseQuantity(text, quantity);
    return typed === null ? text.trim() : format(typed);
  }

  function validate(text: string): string | undefined {
    if (text === '') return undefined;
    let typed = parseQuantity(text, quantity);
    if (typed !== null && typed >= 0 && typed <= max) return undefined;
    return invalid({ max: `${Math.floor(max * quantity.factor)}`, unit });
  }
</script>

<div class="row">
  <span class="label">
    {label}
    <small>{detail}</small>
  </span>
  <div class="field">
    <SavedTextField
      {label}
      labelHidden
      {unit}
      inputmode={quantity.decimals.max > 0 ? 'decimal' : 'numeric'}
      placeholder="–"
      value={value === undefined ? '' : format(value)}
      {normalize}
      {validate}
      onfocus={(event) => {
        selectText(event);
        onFocus();
      }}
      onSave={async (text) => onChange(parseQuantity(text, quantity))}
    />
  </div>
</div>

<style>
  /* With large text, the field wraps below the label. */
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-2);
  }

  .label {
    flex: 1 1 5.5rem;
    min-width: 0;
    font: var(--text-row-label);
    /* A long word breaks in a narrow side panel and with large text, so that the field does not cover it. */
    overflow-wrap: anywhere;
    hyphens: auto;
  }

  small {
    display: block;
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  .field {
    /* Without a width, older WebViews use the wide default size of the input to wrap the row. */
    width: 7.5rem;
    min-width: 0;
  }
</style>
