<!--
@component
Tells that Updraft detects a point only near its center, although the map shows its zone.
-->

<script lang="ts">
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /** Whether the note also tells what is missing for an AAT. */
    isAat: boolean;
  };

  let { isAat }: Props = $props();
</script>

<p>
  <span class="i-mdi-information-outline" aria-hidden="true"></span>
  {isAat ? m.task_zones_unused_aat() : m.task_zones_unused()}
</p>

<style>
  p {
    display: flex;
    gap: var(--space-3);
    margin: 0;
    padding: var(--space-3) var(--space-4) var(--space-1);
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  /* The text starts below the names of the points. */
  span {
    flex: 0 0 auto;
    width: 2rem;
    font-size: 1.5rem;
  }
</style>
