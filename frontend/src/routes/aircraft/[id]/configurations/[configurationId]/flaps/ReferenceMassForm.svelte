<script lang="ts">
  import type { MassUnit } from '#lib/protocol/generated/MassUnit.js';

  import { untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import { selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import { QuantityField } from '#lib/quantity-field.svelte.js';
  import { massQuantity } from '#lib/quantity.js';
  import TextField from '#lib/TextField.svelte';

  type Props = {
    mass: number | null;
    unit: MassUnit;
    /** Saves the mass in kilograms. An empty field gives `null`. */
    onSave: (mass: number | null) => Promise<void>;
  };

  let { mass, unit, onSave }: Props = $props();

  // The field keeps the text of the pilot when the stored mass changes.
  const field = untrack(() => new QuantityField(massQuantity(unit)));
  field.fill(untrack(() => mass));

  let problem = $state<string>();
  let failed = $state(false);
  let pending = $state(false);

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    let valid = field.text.trim() === '' || (field.value ?? 0) > 0;
    problem = valid ? undefined : m.wing_area_invalid();
    if (pending || problem) return;
    pending = true;
    failed = false;
    try {
      await onSave(field.value);
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }
</script>

<form onsubmit={save}>
  <TextField
    type="text"
    label={m.reference_mass_label()}
    labelHidden
    unit={field.quantity.unit}
    inputmode="decimal"
    autocomplete="off"
    enterkeyhint="done"
    error={problem}
    onfocus={selectText}
    oninput={() => (problem = undefined)}
    bind:value={field.text}
  />
  {#if failed}<p class="error" role="alert">{m.aircraft_change_failed()}</p>{/if}
  <Button type="submit" size="large" disabled={pending} loading={pending}>{m.save()}</Button>
</form>

<style>
  form {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  .error {
    margin: 0;
    color: var(--color-error-text);
    font: var(--text-caption);
    font-weight: 500;
  }
</style>
