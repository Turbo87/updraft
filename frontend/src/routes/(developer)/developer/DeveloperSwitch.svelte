<!--
@component
A labelled switch for one of the developer settings. A pending change disables the switch, and a
failed change shows an error below it.
-->
<script lang="ts">
  import Checkbox from '#lib/Checkbox.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    label: string;
    /** A drawback of the switched-on state. It shows below the label in both states. */
    warning?: string;
    checked: boolean;
    onChange: (checked: boolean) => Promise<void>;
  };

  let { label, warning, checked, onChange }: Props = $props();

  let pending = $state(false);
  let failed = $state(false);

  async function change(event: Event & { currentTarget: HTMLInputElement }): Promise<void> {
    let next = event.currentTarget.checked;
    // The switch keeps its position until the setting has changed.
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
    {#if warning}
      <span class="warning">{warning}</span>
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
    padding: var(--space-2) var(--space-5);
    font: var(--text-row-label);
    cursor: pointer;
  }

  .warning {
    display: block;
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  .pending {
    cursor: wait;
  }

  p {
    margin: 0;
    padding: var(--space-3) var(--space-5);
    border-block-start: 1px solid var(--color-separator);
    color: var(--color-error-text);
    font: var(--text-row-detail);
  }
</style>
