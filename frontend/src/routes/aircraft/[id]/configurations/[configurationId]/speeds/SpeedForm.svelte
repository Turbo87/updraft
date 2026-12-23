<script lang="ts">
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import { focusNextField, selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import { QuantityField } from '#lib/quantity-field.svelte.js';
  import { formatDisplayQuantity, massQuantity, speedQuantity } from '#lib/quantity.js';
  import TextField from '#lib/TextField.svelte';

  type Props = {
    /** The name of the speed. It is the title of the dialog, so a single field hides it. */
    label: string;
    speed: number | null;
    /** The speed that Updraft uses when the field is empty. */
    fallback: number | null;
    /** The mass in kilograms at which the speed is valid. Other speeds have no field for a mass. */
    mass?: number | null;
    units: UnitSettings;
    /** The values of the preset, when the stored values differ from them. */
    preset?: { speed: number; mass: number | null };
    /** Saves the values in SI units. An empty field gives `null`. */
    onSave: (speed: number | null, mass: number | null) => Promise<void>;
  };

  let { label, speed, fallback, mass, units, preset, onSave }: Props = $props();

  // The fields keep the texts of the pilot when the stored speed changes.
  const speedField = untrack(() => new QuantityField(speedQuantity(units.speed)));
  const massField = untrack(() => new QuantityField(massQuantity(units.mass)));
  speedField.fill(untrack(() => speed));
  massField.fill(untrack(() => mass));

  let hasMass = $derived(mass !== undefined);
  let speedProblem = $state<string>();
  let massProblem = $state<string>();
  let failed = $state(false);
  let pending = $state(false);

  function problem({ text, value }: QuantityField): string | undefined {
    return text.trim() === '' || (value ?? 0) > 0 ? undefined : m.wing_area_invalid();
  }

  function usePreset(speed: number, mass: number | null): void {
    speedField.fill(speed);
    massField.fill(mass);
    speedProblem = undefined;
    massProblem = undefined;
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    speedProblem = problem(speedField);
    massProblem = problem(massField);
    // An empty speed restores the preset, so a new mass would get lost.
    if (speedField.text.trim() === '' && massField.differsFrom(mass)) {
      speedProblem = m.wing_area_invalid();
    }
    if (pending || speedProblem || massProblem) return;
    pending = true;
    failed = false;
    try {
      await onSave(speedField.value, massField.value);
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }
</script>

<!-- The fields handle Enter, so the form needs no keyboard access of its own. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form onsubmit={save} onkeydown={focusNextField}>
  <TextField
    type="text"
    label={hasMass ? m.speed_label() : label}
    labelHidden={!hasMass}
    unit={speedField.quantity.unit}
    placeholder={fallback === null
      ? undefined
      : formatDisplayQuantity(fallback, speedField.quantity)}
    inputmode="decimal"
    autocomplete="off"
    enterkeyhint={hasMass ? 'next' : 'done'}
    error={speedProblem}
    onfocus={selectText}
    oninput={() => (speedProblem = undefined)}
    bind:value={speedField.text}
  />
  {#if hasMass}
    <TextField
      type="text"
      label={m.stall_speed_mass_label()}
      unit={massField.quantity.unit}
      inputmode="decimal"
      autocomplete="off"
      enterkeyhint="done"
      error={massProblem}
      onfocus={selectText}
      oninput={() => (massProblem = undefined)}
      bind:value={massField.text}
    />
  {/if}
  {#if failed}<p class="error" role="alert">{m.change_failed()}</p>{/if}
  <div class="buttons">
    {#if preset}
      {let { speed, mass } = $derived(preset)}
      <Button size="large" variant="secondary" onclick={() => usePreset(speed, mass)}>
        {m.use_preset_polar()}
      </Button>
    {/if}
    <Button type="submit" size="large" disabled={pending} loading={pending}>{m.save()}</Button>
  </div>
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

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
  }

  .buttons > :global(button) {
    flex: 1 1 auto;
  }
</style>
