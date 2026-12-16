<script lang="ts">
  import type { FlapSetting } from '#lib/protocol/generated/FlapSetting.js';
  import type { SpeedUnit } from '#lib/units.js';

  import { untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import { focusNextField, selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import { QuantityField } from '#lib/quantity-field.svelte.js';
  import { formatDisplayQuantity, speedQuantity } from '#lib/quantity.js';
  import TextField from '#lib/TextField.svelte';

  type Props = {
    /** The stored setting, or `undefined` for a new setting. */
    setting?: FlapSetting;
    unit: SpeedUnit;
    /** The mass with its unit at which the best speeds are valid. */
    massText?: string;
    onSave: (setting: FlapSetting) => Promise<void>;
    onRemove?: () => Promise<void>;
  };

  let { setting, unit, massText, onSave, onRemove }: Props = $props();

  // The fields keep the texts of the pilot when the stored setting changes.
  let name = $state(untrack(() => setting?.name ?? ''));
  const bestFrom = untrack(() => new QuantityField(speedQuantity(unit)));
  const max = untrack(() => new QuantityField(speedQuantity(unit)));
  bestFrom.fill(untrack(() => setting?.bestFromMetersPerSecond));
  max.fill(untrack(() => setting?.maxMetersPerSecond));

  let nameProblem = $state<string>();
  let bestFromProblem = $state<string>();
  let maxProblem = $state<string>();
  let failed = $state(false);
  let pending = $state<'save' | 'remove'>();

  function speedProblem({ text, value }: QuantityField): string | undefined {
    return text.trim() === '' || (value ?? 0) > 0 ? undefined : m.wing_area_invalid();
  }

  /** Returns the setting, or `undefined` and shows the problems if a value is missing or wrong. */
  function validate(): FlapSetting | undefined {
    let newName = name.trim();
    nameProblem = newName ? undefined : m.configuration_name_missing();

    bestFromProblem = speedProblem(bestFrom);
    maxProblem = speedProblem(max);
    let from = bestFrom.value;
    if (!bestFromProblem && !maxProblem && from !== null && max.value !== null) {
      let speed = `${formatDisplayQuantity(from, bestFrom.quantity)}\u00a0${unit}`;
      if (max.value <= from) maxProblem = m.flap_max_too_low({ speed });
    }

    if (nameProblem || bestFromProblem || maxProblem) return undefined;
    return { name: newName, bestFromMetersPerSecond: from, maxMetersPerSecond: max.value };
  }

  async function run(action: 'save' | 'remove', change: () => Promise<void>): Promise<void> {
    if (pending) return;
    pending = action;
    failed = false;
    try {
      await change();
    } catch {
      failed = true;
    } finally {
      pending = undefined;
    }
  }

  function save(event: SubmitEvent): void {
    event.preventDefault();
    let newSetting = validate();
    if (newSetting) void run('save', () => onSave(newSetting));
  }
</script>

<!-- The fields handle Enter, so the form needs no keyboard access of its own. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form onsubmit={save} onkeydown={focusNextField}>
  <TextField
    type="text"
    label={m.flap_name_label()}
    autocomplete="off"
    enterkeyhint="next"
    error={nameProblem}
    oninput={() => (nameProblem = undefined)}
    bind:value={name}
  />
  <TextField
    type="text"
    label={m.flap_best_from_label()}
    unit={bestFrom.quantity.unit}
    inputmode="decimal"
    autocomplete="off"
    enterkeyhint="next"
    {...massText && { hint: m.flap_best_from_hint({ mass: massText }) }}
    error={bestFromProblem}
    onfocus={selectText}
    oninput={() => (bestFromProblem = undefined)}
    bind:value={bestFrom.text}
  />
  <TextField
    type="text"
    label={m.flap_max_label()}
    unit={max.quantity.unit}
    inputmode="decimal"
    autocomplete="off"
    enterkeyhint="done"
    error={maxProblem}
    onfocus={selectText}
    oninput={() => (maxProblem = undefined)}
    bind:value={max.text}
  />
  {#if failed}<p class="error" role="alert">{m.aircraft_change_failed()}</p>{/if}
  <div class="buttons">
    {#if onRemove}
      <Button
        size="large"
        variant="destructive-outline"
        disabled={pending !== undefined}
        loading={pending === 'remove'}
        onclick={() => void run('remove', onRemove)}
      >
        {m.remove_flap_setting()}
      </Button>
    {/if}
    <Button
      type="submit"
      size="large"
      disabled={pending !== undefined}
      loading={pending === 'save'}
    >
      {m.save()}
    </Button>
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
