<!--
@component
Marks the next point of the task, to which the pilot flies.
-->

<script lang="ts">
  import { m } from '#lib/paraglide/messages.js';
</script>

<strong><span class="i-mdi-navigation" aria-hidden="true"></span> {m.task_next()}</strong>

<style>
  strong {
    color: var(--color-success-text);
    font-weight: 700;
  }

  span {
    display: inline-block;
    vertical-align: -0.125em;
  }
</style>
