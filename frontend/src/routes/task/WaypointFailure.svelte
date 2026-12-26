<!--
@component
Tells that Updraft could not load the waypoints.
-->

<script lang="ts">
  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = { onRetry: () => void };

  let { onRetry }: Props = $props();
</script>

<div>
  <p role="alert">{m.waypoint_load_failed()}</p>
  <Button onclick={onRetry}>{m.retry()}</Button>
</div>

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
