<!--
@component
The layout of a question to the pilot at the bottom of the map: a text and the large buttons for the answer.

The text and the buttons are in one row when there is space for both. The sizes follow large text only up
to a limit, because the bar must not cover the target bar and the Main Menu control.
-->

<script lang="ts">
  import type { Snippet } from 'svelte';

  type Props = {
    /** The accessible name of the bar. */
    label: string;
    /** The question. Screen readers announce its changes. */
    text: Snippet;
    /** One or more large buttons, which get the same width. */
    actions: Snippet;
    /** The content below the text and the buttons, such as an error. */
    children?: Snippet;
  };

  let { label, text, actions, children }: Props = $props();
</script>

<div class="bar" role="group" aria-label={label}>
  <p role="status">{@render text()}</p>
  <div class="actions">{@render actions()}</div>
  {@render children?.()}
</div>

<style>
  .bar {
    container-type: inline-size;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    box-sizing: border-box;
    width: 100%;
    max-width: 34rem;
    padding: 12px;
    border-radius: var(--radius-card);
    background: var(--color-map-overlay-surface);
    box-shadow: var(--shadow-overlay);
    color: var(--color-map-overlay-text);
    user-select: none;
  }

  p {
    display: flex;
    flex: 1 0 auto;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 0 8px;
    max-width: 100%;
    margin: 0;
    font: 600 min(1.125rem, 24px, 7.5cqi) / 1.2 var(--font-ui);
  }

  .actions {
    display: grid;
    flex: 1 1 240px;
    grid-auto-columns: minmax(0, 1fr);
    grid-auto-flow: column;
    gap: 8px;
  }

  .actions > :global(button) {
    height: min(var(--button-height-flight), 64px);
    padding-inline: 4px;
    font-size: min(1.125rem, 24px, 7.5cqi);
  }
</style>
