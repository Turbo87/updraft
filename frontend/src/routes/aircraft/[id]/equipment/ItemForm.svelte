<!--
@component
The form for an item of equipment or for a trim ballast. Both have a name and an optional
arm. The content has the fields for the masses.
-->

<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { CenterOfGravityUnit } from '#lib/protocol/generated/CenterOfGravityUnit.js';

  import { untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import { focusNextField } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import { QuantityField } from '#lib/quantity-field.svelte.js';
  import { centerOfGravityQuantity } from '#lib/quantity.js';
  import TextField from '#lib/TextField.svelte';
  import ArmField from '../ArmField.svelte';

  /** The values that each item has. */
  type Item = { name: string; armMeters: number | null };

  type Props = {
    /** The stored item, or `undefined` for a new item. */
    item?: Item;
    /** The names that the item cannot have. */
    otherNames: string[];
    unit: CenterOfGravityUnit;
    removeLabel: string;
    children: Snippet;
    /** Shows the problems of the masses and returns whether they are valid. */
    validateMasses: () => boolean;
    onSave: (item: Item) => Promise<void>;
    onRemove?: () => Promise<void>;
  };

  let { item, otherNames, unit, removeLabel, children, validateMasses, onSave, onRemove }: Props =
    $props();

  // The fields keep the texts of the pilot when the stored item changes.
  let name = $state(untrack(() => item?.name ?? ''));
  const arm = untrack(() => new QuantityField(centerOfGravityQuantity(unit)));
  arm.fill(untrack(() => item?.armMeters));

  let nameProblem = $state<string>();
  let armProblem = $state<string>();
  let failed = $state(false);
  let pending = $state<'save' | 'remove'>();

  /** Returns the item, or `undefined` and shows the problems if a value is missing or wrong. */
  function validate(): Item | undefined {
    let newName = name.trim();
    let key = newName.toLowerCase();
    nameProblem = undefined;
    if (!newName) nameProblem = m.configuration_name_missing();
    else if (otherNames.some((other) => other.trim().toLowerCase() === key)) {
      nameProblem = m.item_name_used();
    }
    armProblem = arm.text.trim() && arm.value === null ? m.arm_invalid() : undefined;

    if (!validateMasses() || nameProblem || armProblem) return undefined;
    return { name: newName, armMeters: arm.value };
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
    let newItem = validate();
    if (newItem) void run('save', () => onSave(newItem));
  }
</script>

<!-- The fields handle Enter, so the form needs no keyboard access of its own. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form onsubmit={save} onkeydown={focusNextField}>
  <TextField
    type="text"
    label={m.item_name_label()}
    autocomplete="off"
    enterkeyhint="next"
    error={nameProblem}
    oninput={() => (nameProblem = undefined)}
    bind:value={name}
  />
  {@render children()}
  <ArmField {arm} error={armProblem} oninput={() => (armProblem = undefined)} />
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
        {removeLabel}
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
