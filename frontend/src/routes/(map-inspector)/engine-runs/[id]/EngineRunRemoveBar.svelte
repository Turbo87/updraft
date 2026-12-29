<!--
@component
The action bar of the engine run details. It removes the engine run without a confirmation, and then has a
button to undo this.

The bar ignores taps for 600 ms after it opens, after each tap, and after each change of `removed`.
-->

<script lang="ts">
  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { TapLock } from '#lib/tap-lock.js';

  type Props = {
    removed: boolean;
    /** Removes the engine run, or brings it back. */
    onChange: (removed: boolean) => void;
  };

  let { removed, onChange }: Props = $props();

  const tapLock = new TapLock();

  function toggle(event: MouseEvent) {
    if (tapLock.ignores(event)) return;
    tapLock.lock();
    onChange(!removed);
  }

  $effect(() => {
    void removed;
    tapLock.lock();
  });
</script>

{#if removed}
  <div class="removed">
    <p role="status">{m.engine_run_removed()}</p>
    <Button size="large" variant="secondary" onclick={toggle}>{m.engine_run_undo()}</Button>
  </div>
{:else}
  <Button size="large" style="width: 100%" variant="destructive-outline" onclick={toggle}>
    {m.engine_run_remove()}
  </Button>
{/if}

<style>
  .removed {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  p {
    margin: 0;
    font: var(--text-row-label);
  }
</style>
