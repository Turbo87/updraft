<script lang="ts">
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { Limits } from './limits.js';

  import { untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import { rangeText } from '#lib/center-of-gravity/center-of-gravity.js';
  import { focusNextField, selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import { QuantityField } from '#lib/quantity-field.svelte.js';
  import { centerOfGravityQuantity, massQuantity } from '#lib/quantity.js';
  import TextField from '#lib/TextField.svelte';
  import ArmField from '../../../ArmField.svelte';

  type Props = {
    /** The stored limits, or `undefined` for new limits. */
    limits?: Limits;
    /**
     * The other limits of the configuration. With other limits, each pair of limits needs a mass.
     * When the only other limits have no mass yet, the form also asks for their mass.
     */
    otherLimits: Limits[];
    units: UnitSettings;
    /** Saves all limits of the configuration. */
    onSave: (limits: Limits[]) => Promise<void>;
    onRemove?: () => Promise<void>;
  };

  let { limits, otherLimits, units: currentUnits, onSave, onRemove }: Props = $props();

  // The fields keep the texts of the pilot when the stored values change.
  const units = untrack(() => currentUnits);
  const others = untrack(() => otherLimits);
  const otherWithoutMass = others.find(({ mass }) => mass === null);
  const massUnit = massQuantity(units.mass);
  const armUnit = centerOfGravityQuantity(units.centerOfGravity);

  const otherMass = new QuantityField(massUnit);
  const mass = new QuantityField(massUnit);
  const forward = new QuantityField(armUnit);
  const caution = new QuantityField(armUnit);
  const aft = new QuantityField(armUnit);
  untrack(() => {
    mass.fill(limits?.mass);
    forward.fill(limits?.range.forwardMeters);
    caution.fill(limits?.range.cautionMeters);
    aft.fill(limits?.range.aftMeters);
  });

  let otherMassProblem = $state<string>();
  let massProblem = $state<string>();
  let forwardProblem = $state<string>();
  let cautionProblem = $state<string>();
  let aftProblem = $state<string>();
  let failed = $state(false);
  let pending = $state<'save' | 'remove'>();

  /** Returns all limits, or `undefined` and shows the problems if a value is missing or wrong. */
  function validate(): Limits[] | undefined {
    let newOthers = others.map((other) => ({ ...other, mass: other.mass ?? otherMass.value }));
    otherMassProblem = undefined;
    massProblem = undefined;
    if (otherWithoutMass && !((otherMass.value ?? 0) > 0)) otherMassProblem = m.mass_invalid();
    if (others.length > 0) {
      if (!((mass.value ?? 0) > 0)) massProblem = m.mass_invalid();
      else if (newOthers.some((other) => other.mass === mass.value)) {
        massProblem = m.center_of_gravity_limit_mass_used();
      }
    }
    forwardProblem = forward.value === null ? m.arm_invalid() : undefined;
    aftProblem = aft.value === null ? m.arm_invalid() : undefined;
    if (forward.value !== null && aft.value !== null && forward.value >= aft.value) {
      aftProblem = m.center_of_gravity_limit_order();
    }
    cautionProblem = undefined;
    if (caution.text.trim() !== '' && !forwardProblem && !aftProblem) {
      let start = caution.value;
      let between = start !== null && start >= forward.value! && start <= aft.value!;
      if (!between) cautionProblem = m.center_of_gravity_caution_invalid();
    }
    if (otherMassProblem || massProblem || forwardProblem || cautionProblem || aftProblem) {
      return undefined;
    }

    let range = {
      forwardMeters: forward.value!,
      cautionMeters: caution.value,
      aftMeters: aft.value!,
    };
    return [...newOthers, { mass: others.length > 0 ? mass.value : null, range }];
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
    let newLimits = validate();
    if (newLimits) void run('save', () => onSave(newLimits));
  }
</script>

{#snippet massField(
  label: string,
  field: QuantityField,
  error: string | undefined,
  clear: () => void,
)}
  <TextField
    type="text"
    {label}
    unit={massUnit.unit}
    inputmode="decimal"
    autocomplete="off"
    enterkeyhint="next"
    {error}
    onfocus={selectText}
    oninput={clear}
    bind:value={field.text}
  />
{/snippet}

<!-- The fields handle Enter, so the form needs no keyboard access of its own. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form onsubmit={save} onkeydown={focusNextField}>
  {#if otherWithoutMass}
    {let range = $derived(rangeText(otherWithoutMass.range, units.centerOfGravity))}
    {@render massField(
      m.center_of_gravity_existing_mass({ range }),
      otherMass,
      otherMassProblem,
      () => (otherMassProblem = undefined),
    )}
    <h3>{m.center_of_gravity_new_limits()}</h3>
  {/if}
  {#if others.length > 0}
    {@render massField(
      m.center_of_gravity_limit_mass(),
      mass,
      massProblem,
      () => (massProblem = undefined),
    )}
  {/if}
  <ArmField
    label={m.center_of_gravity_forward_limit()}
    arm={forward}
    enterkeyhint="next"
    error={forwardProblem}
    oninput={() => (forwardProblem = undefined)}
  />
  <ArmField
    label={m.center_of_gravity_caution_label()}
    hint={m.center_of_gravity_caution_hint()}
    arm={caution}
    enterkeyhint="next"
    error={cautionProblem}
    oninput={() => (cautionProblem = undefined)}
  />
  <ArmField
    label={m.center_of_gravity_aft_limit()}
    arm={aft}
    error={aftProblem}
    oninput={() => (aftProblem = undefined)}
  />
  {#if failed}<p role="alert">{m.change_failed()}</p>{/if}
  <div class="buttons">
    {#if onRemove}
      <Button
        size="large"
        variant="destructive-outline"
        disabled={pending !== undefined}
        loading={pending === 'remove'}
        onclick={() => void run('remove', onRemove)}
      >
        {m.center_of_gravity_remove_limits()}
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

  h3 {
    margin: 0;
    padding-block-start: var(--space-4);
    border-block-start: 1px solid var(--color-separator);
    font: var(--text-row-label);
    font-weight: 700;
  }

  p {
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
