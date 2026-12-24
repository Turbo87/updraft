<!--
@component
A row with a label and a switch that changes a value. A pending change disables the switch, and a
failed change shows an error below the row.

`--switch-row-inset` sets the space at the start and the end of the row.
-->

<script lang="ts">
  import Checkbox from '#lib/Checkbox.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    label: string;
    /** A text of any length below the label. */
    description?: string;
    checked: boolean;
    onChange: (checked: boolean) => Promise<void>;
  };

  let { label, description, checked, onChange }: Props = $props();

  let pending = $state(false);
  let failed = $state(false);

  async function change(event: Event & { currentTarget: HTMLInputElement }): Promise<void> {
    let next = event.currentTarget.checked;
    // The switch keeps its position until `checked` changes.
    event.currentTarget.checked = checked;
    pending = true;
    failed = false;
    try {
      await onChange(next);
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }
</script>

<label class={{ pending }}>
  <span>
    {label}
    {#if description}
      <span class="description">{description}</span>
    {/if}
  </span>
  <Checkbox {checked} disabled={pending} onchange={change} />
</label>
{#if failed}
  <p role="alert">{m.change_failed()}</p>
{/if}

<style>
  label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: var(--target-min);
    padding: var(--space-2) var(--switch-row-inset, var(--space-5));
    font: var(--text-row-label);
    cursor: pointer;
  }

  .description {
    display: block;
    color: var(--color-normal-text);
    font: var(--text-caption);
  }

  .pending {
    cursor: wait;
  }

  p {
    margin: 0;
    padding: var(--space-3) var(--switch-row-inset, var(--space-5));
    border-block-start: 1px solid var(--color-separator);
    color: var(--color-error-text);
    font: var(--text-row-detail);
  }
</style>
