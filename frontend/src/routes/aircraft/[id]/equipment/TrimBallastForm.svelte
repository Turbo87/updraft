<script lang="ts">
  import type { TrimBallast } from '#lib/protocol/generated/TrimBallast.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { untrack } from 'svelte';

  import { selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import { QuantityField } from '#lib/quantity-field.svelte.js';
  import { massQuantity } from '#lib/quantity.js';
  import TextField from '#lib/TextField.svelte';
  import ItemForm from './ItemForm.svelte';

  type Props = {
    /** The stored trim ballast, or `undefined` for a new one. */
    ballast?: TrimBallast;
    otherNames: string[];
    units: UnitSettings;
    onSave: (ballast: TrimBallast) => Promise<void>;
    onRemove?: () => Promise<void>;
  };

  let { ballast, otherNames, units, onSave, onRemove }: Props = $props();

  const quantity = untrack(() => massQuantity(units.mass));
  const max = new QuantityField(quantity);
  max.fill(untrack(() => ballast?.maxMass));
  const piece = new QuantityField(quantity);
  piece.fill(untrack(() => ballast?.pieceMass ?? 1));
  let maxProblem = $state<string>();
  let pieceProblem = $state<string>();

  function validate(): boolean {
    let maxMass = max.value ?? 0;
    let pieceMass = piece.value ?? 0;
    maxProblem = maxMass > 0 ? undefined : m.mass_invalid();
    pieceProblem = pieceMass > 0 ? undefined : m.mass_invalid();
    if (!maxProblem && pieceMass > maxMass) pieceProblem = m.trim_ballast_piece_too_heavy();
    return !maxProblem && !pieceProblem;
  }
</script>

<ItemForm
  item={ballast}
  {otherNames}
  unit={units.centerOfGravity}
  removeLabel={m.remove_trim_ballast()}
  validateMasses={validate}
  onSave={({ name, armMeters }) =>
    onSave({ name, maxMass: max.value ?? 0, pieceMass: piece.value ?? 0, armMeters })}
  {onRemove}
>
  <TextField
    type="text"
    label={m.trim_ballast_max_label()}
    unit={quantity.unit}
    inputmode="decimal"
    autocomplete="off"
    enterkeyhint="next"
    error={maxProblem}
    onfocus={selectText}
    oninput={() => (maxProblem = undefined)}
    bind:value={max.text}
  />
  <TextField
    type="text"
    label={m.trim_ballast_piece_label()}
    unit={quantity.unit}
    inputmode="decimal"
    autocomplete="off"
    enterkeyhint="next"
    error={pieceProblem}
    onfocus={selectText}
    oninput={() => (pieceProblem = undefined)}
    bind:value={piece.text}
  />
</ItemForm>
