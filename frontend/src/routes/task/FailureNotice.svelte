<!--
@component
Tells that a change of the task was rejected or not saved. It shows nothing without a failure.
-->

<script lang="ts">
  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /** Whether the core rejected a change. */
    rejected: boolean;
    /** Saves the task again after a failed save, or `undefined` without a failed save. */
    onSave?: () => void;
    /** Whether `onSave` is still running. */
    saving?: boolean;
  };

  let { rejected, onSave, saving = false }: Props = $props();
</script>

{#if rejected || onSave}
  <div>
    <p role="alert">{m.task_failed()}</p>
    {#if onSave}<Button onclick={onSave} loading={saving}>{m.retry()}</Button>{/if}
  </div>
{/if}

<style>
  div {
    display: grid;
    gap: var(--space-3);
    justify-items: start;
    padding: var(--space-3) var(--space-4);
  }

  p {
    margin: 0;
  }
</style>
