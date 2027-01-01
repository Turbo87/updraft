<!--
@component
An image of a waypoint in its full aspect ratio, or a message if the image cannot be shown.
-->

<script lang="ts">
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    src: string;
    /** The position in the images of the waypoint, counted from 1. */
    number: number;
  };

  let { src, number }: Props = $props();
  let failed = $state(false);
</script>

{#if failed}
  <p>{m.waypoint_image_failed()}</p>
{:else}
  <img {src} alt={m.waypoint_image({ number })} onerror={() => (failed = true)} />
{/if}

<style>
  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-body);
  }

  /* The image fits between the header and the actions of the screen, so the pilot can see all of it
     without scrolling. The 2 px are the borders of the header and the actions. */
  img {
    --bars-height: calc(
      var(--button-height-flight) + var(--target-min) + 2 * var(--space-3) + 2px +
        var(--safe-area-top) + var(--safe-area-bottom)
    );
    display: block;
    max-width: 100%;
    max-height: max(12rem, calc(100vh - var(--bars-height)));
    border-radius: var(--radius-card);
  }
</style>
