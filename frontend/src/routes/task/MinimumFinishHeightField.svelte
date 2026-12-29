<!--
@component
A row with a text field for the minimum finish height. An empty field means that there is none.
-->

<script lang="ts">
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';

  import { selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import { altitudeQuantity, formatDisplayQuantity, parseQuantity } from '#lib/quantity.js';
  import SavedTextField from '#lib/SavedTextField.svelte';

  type Props = {
    /** The height above MSL. */
    meters: number | undefined;
    unit: AltitudeUnit;
    onChange: (meters: number | null) => void;
    /** Runs when the pilot starts to type. */
    onFocus: () => void;
  };

  let { meters, unit, onChange, onFocus }: Props = $props();

  /** The limit of the core. */
  const MAX_METERS = 5000;

  const quantity = $derived(altitudeQuantity(unit));

  function format(meters: number): string {
    return formatDisplayQuantity(meters, quantity);
  }

  /** Returns a number in the form of the shown value, so that an equal number is no change. */
  function normalize(text: string): string {
    let height = parseQuantity(text, quantity);
    return height === null ? text.trim() : format(height);
  }

  function validate(text: string): string | undefined {
    if (text === '') return undefined;
    let height = parseQuantity(text, quantity);
    if (height !== null && height >= 0 && height <= MAX_METERS) return undefined;
    return m.task_minimum_finish_height_invalid({ max: format(MAX_METERS), unit });
  }
</script>

<div class="row">
  <span class="label">
    {m.task_minimum_finish_height()}
    <small>{m.task_minimum_finish_height_detail()}</small>
  </span>
  <div class="field">
    <SavedTextField
      label={m.task_minimum_finish_height()}
      labelHidden
      {unit}
      inputmode="numeric"
      placeholder="–"
      value={meters === undefined ? '' : format(meters)}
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
