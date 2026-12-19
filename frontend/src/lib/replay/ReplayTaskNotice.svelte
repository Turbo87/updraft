<!--
@component
Explains on the task page that the changes apply only to the replay.
-->

<script lang="ts">
  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';
</script>

<div class="notice">
  <Card>
    <div class="scope">
      <span aria-hidden="true" class="i-updraft-replay icon"></span>
      <div>
        <h2>{m.replay_task_notice()}</h2>
        <p>{m.replay_task_notice_hint()}</p>
      </div>
    </div>
  </Card>
</div>

<style>
  .notice {
    margin-block-end: var(--space-6);
  }

  h2,
  p {
    margin: 0;
  }

  .scope {
    display: flex;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-5);
  }

  .icon {
    flex: 0 0 auto;
    color: var(--color-text-muted);
    font-size: 1.5rem;
    line-height: 1;
  }

  h2 {
    font: var(--text-row-label);
  }

  p {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }
</style>
