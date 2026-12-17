<script lang="ts">
  import type { Equipment } from '#lib/protocol/generated/Equipment.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { untrack } from 'svelte';

  import { selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import { QuantityField } from '#lib/quantity-field.svelte.js';
  import { massQuantity } from '#lib/quantity.js';
  import TextField from '#lib/TextField.svelte';
  import ItemForm from './ItemForm.svelte';

  type Props = {
    /** The stored item, or `undefined` for a new item. */
    item?: Equipment;
    otherNames: string[];
    units: UnitSettings;
    onSave: (item: Equipment) => Promise<void>;
    onRemove?: () => Promise<void>;
  };

  let { item, otherNames, units, onSave, onRemove }: Props = $props();

  const mass = untrack(() => new QuantityField(massQuantity(units.mass)));
  mass.fill(untrack(() => item?.mass));
  let problem = $state<string>();

  function validate(): boolean {
    problem = (mass.value ?? 0) > 0 ? undefined : m.mass_invalid();
    return !problem;
  }
</script>

<ItemForm
  {item}
  {otherNames}
  unit={units.centerOfGravity}
  removeLabel={m.remove_equipment()}
  validateMasses={validate}
  onSave={({ name, armMeters }) => onSave({ name, mass: mass.value ?? 0, armMeters })}
  {onRemove}
>
  <TextField
    type="text"
    label={m.item_mass_label()}
    unit={mass.quantity.unit}
    inputmode="decimal"
    autocomplete="off"
    enterkeyhint="next"
    error={problem}
    onfocus={selectText}
    oninput={() => (problem = undefined)}
    bind:value={mass.text}
  />
</ItemForm>
