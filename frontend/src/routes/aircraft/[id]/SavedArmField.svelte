<!--
@component
An optional arm on a page that saves each value when the pilot leaves the field. It has a
button that changes the sign and a button that restores the value of the preset.
-->

<script lang="ts">
  import type { CenterOfGravityUnit } from '#lib/protocol/generated/CenterOfGravityUnit.js';

  import { selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import { centerOfGravityQuantity, formatDisplayQuantity, parseQuantity } from '#lib/quantity.js';
  import PresetTextField from './PresetTextField.svelte';

  type Props = {
    label: string;
    /** The arm in meters, or `null` if it is not known. */
    value: number | null;
    /** The arm of the preset in meters, or `null` if the preset does not have it. */
    presetValue: number | null;
    unit: CenterOfGravityUnit;
    hint?: string;
    /** Saves the arm in meters. `null` is an empty field or the value of the preset. */
    onSave: (armMeters: number | null) => Promise<void>;
  };

  let { label, value, presetValue, unit, hint, onSave }: Props = $props();

  let quantity = $derived(centerOfGravityQuantity(unit));

  function format(armMeters: number | null): string | null {
    return armMeters === null ? null : formatDisplayQuantity(armMeters, quantity);
  }

  function parse(text: string | null): number | null {
    return text === null ? null : parseQuantity(text, quantity);
  }
</script>

<PresetTextField
  {label}
  signLabel={m.arm_change_sign()}
  unit={quantity.unit}
  placeholder={m.arm_unknown()}
  inputmode="decimal"
  onfocus={selectText}
  value={format(value) ?? ''}
  presetValue={format(presetValue)}
  hint={() => hint}
  validate={(text) => (text === '' || parse(text) !== null ? undefined : m.arm_invalid())}
  onSave={(text) => onSave(parse(text))}
/>
