<!--
@component
The badge in the screen header during a replay.
-->

<script lang="ts">
  import { m } from '#lib/paraglide/messages.js';
</script>

<span class="badge">
  <span aria-hidden="true" class="i-updraft-replay icon"></span>
  <span class="sr-only">{m.replay()}</span>
</span>

<style>
  .badge {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: 2.5rem;
    height: 2.5rem;
    margin-inline: auto var(--space-2);
    border-radius: 50%;
    background: light-dark(var(--color-violet-700), var(--color-violet-800));
    color: var(--color-white);
  }

  /* The arrow moves the center of the circle below the center of the icon. */
  .icon {
    font-size: 1.8125rem;
    transform: translateY(-2.5%);
  }
</style>
