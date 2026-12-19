<!--
@component
Replaces the pages for the external devices during a replay.
-->

<script lang="ts">
  import { resolve } from '$app/paths';

  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
</script>

<ScreenScaffold
  backHref={resolve('/settings')}
  backLabel={m.back_to_settings()}
  title={m.external_devices_heading()}
>
  <div class="locked">
    <span aria-hidden="true" class="i-mdi-lock-outline"></span>
    <h2>{m.replay_devices_locked()}</h2>
    <p>{m.replay_devices_locked_hint()}</p>
  </div>
</ScreenScaffold>

<style>
  .locked {
    display: flex;
    min-height: 20rem;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-3);
    padding: var(--space-8) var(--space-5);
    text-align: center;
  }

  span {
    color: var(--color-text-muted);
    font-size: 3rem;
    line-height: 1;
  }

  h2,
  p {
    margin: 0;
  }

  h2 {
    font: 700 1.375rem / 1.25 var(--font-ui);
  }

  p {
    max-width: 18rem;
    color: var(--color-text-muted);
    font: var(--text-body);
  }
</style>
