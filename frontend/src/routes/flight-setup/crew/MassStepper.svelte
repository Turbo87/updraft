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
  import StepperRow from '#lib/StepperRow.svelte';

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

<StepperRow
  {label}
  {detail}
  step="{step} {unit}"
  atMin={mass.shown * quantity.factor <= min}
  failed={mass.failed}
  onDecrease={() => change(-step)}
  onIncrease={() => change(step)}
>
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
</StepperRow>

<style>
  .field {
    /* Without a width, older WebViews use the wide default size of the input to wrap the row. */
    width: 6.25rem;
    min-width: 0;
  }

  .field :global(input) {
    text-align: end;
  }
</style>
