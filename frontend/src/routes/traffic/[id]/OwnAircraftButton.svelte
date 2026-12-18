<script lang="ts">
  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /** Whether the traffic target is marked as the own aircraft. */
    marked: boolean;
    onChange: (marked: boolean) => Promise<void>;
  };

  let { marked, onChange }: Props = $props();

  let busy = $state(false);
  let failed = $state(false);

  async function toggle(): Promise<void> {
    busy = true;
    failed = false;
    try {
      await onChange(!marked);
    } catch {
      failed = true;
    } finally {
      busy = false;
    }
  }
</script>

<div>
  <Button variant="secondary" loading={busy} onclick={() => void toggle()}>
    {marked ? m.own_aircraft_unmark() : m.own_aircraft_mark()}
  </Button>
  {#if failed}<p role="alert">{m.change_failed()}</p>{/if}
  {#if marked}<p>{m.own_aircraft_hint()}</p>{/if}
</div>

<style>
  div {
    display: grid;
    gap: var(--space-2);
    margin-block-start: var(--space-6);
  }

  p {
    margin: 0 var(--space-1);
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  [role='alert'] {
    color: var(--color-danger-subtle-text);
  }
</style>
