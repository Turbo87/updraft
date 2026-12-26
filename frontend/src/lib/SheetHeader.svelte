<!--
@component
The header row of a `MapSheet`: an optional back button, the content, and a
close button. The content sets its own width, so give it `flex: 1` to fill the
space between the buttons.
-->

<script lang="ts">
  import type { Snippet } from 'svelte';

  import IconButton from './IconButton.svelte';
  import { m } from './paraglide/messages.js';

  type Props = {
    /** Removes the space below the row. Pass the `compact` value of the sheet. */
    compact: boolean;
    /** Shows a back button before the content. */
    back?: { label: string; onclick: () => void };
    children?: Snippet;
    /** The accessible name of the close button. By default, it returns to the map. */
    closeLabel?: string;
    /** Runs after the close button. */
    onClose: () => void;
  };

  let { compact, back, children, closeLabel = m.back_to_map(), onClose }: Props = $props();
</script>

<header class={{ compact, 'with-back': back }}>
  {#if back}
    <IconButton icon="i-mdi-arrow-left" label={back.label} variant="plain" onclick={back.onclick} />
  {/if}
  {@render children?.()}
  <IconButton
    class="sheet-header-close"
    icon="i-mdi-close"
    label={closeLabel}
    variant="plain"
    onclick={onClose}
  />
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding: 0 var(--space-2) var(--space-2) var(--space-4);
    transition: padding-bottom var(--duration-base) var(--ease-standard);
  }

  .with-back {
    padding-inline-start: var(--space-1);
  }

  /* The close button sets the height of the compact header. */
  .compact {
    padding-bottom: 0;
  }

  header :global(.sheet-header-close) {
    margin-inline-start: auto;
  }
</style>
