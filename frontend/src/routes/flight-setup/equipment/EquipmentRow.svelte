<!--
@component
An item of equipment with a switch that takes it on board.
-->

<script lang="ts">
  import Checkbox from '#lib/Checkbox.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    label: string;
    /** The mass of the item with its unit. */
    mass: string;
    onBoard: boolean;
    /** Rejects if the change failed. */
    onChange: (onBoard: boolean) => Promise<void>;
  };

  let { label, mass, onBoard, onChange }: Props = $props();

  /** The selected state until the change succeeds or fails. */
  let pending = $state<boolean>();
  let failed = $state(false);

  async function change(onBoard: boolean): Promise<void> {
    pending = onBoard;
    failed = false;
    try {
      await onChange(onBoard);
    } catch {
      failed = true;
    } finally {
      pending = undefined;
    }
  }
</script>

<div>
  <label>
    <span class="name">{label}</span>
    <span class="mass">{mass}</span>
    <Checkbox
      checked={pending ?? onBoard}
      onchange={(event) => void change(event.currentTarget.checked)}
    />
  </label>
  {#if failed}<p role="alert">{m.change_failed()}</p>{/if}
</div>

<style>
  label {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 4rem;
    padding-inline: var(--space-5);
    font: var(--text-row-label);
    cursor: pointer;
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .mass {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    font-variant-numeric: tabular-nums;
  }

  p {
    margin: 0;
    padding: 0 var(--space-5) var(--space-3);
    color: var(--color-error-text);
    font: var(--text-caption);
  }
</style>
