<!--
@component
A drawing of a zone for the button that selects its type. The parent sets the size.
-->

<script lang="ts">
  import type { ZoneType } from '#lib/task/zone-types.js';

  type Props = { type: ZoneType };

  let { type }: Props = $props();
</script>

<svg viewBox="0 0 24 24" fill="none" stroke="currentcolor" stroke-width="2" aria-hidden="true">
  {#if type === 'cylinder'}
    <circle cx="12" cy="12" r="8" />
  {:else if type === 'line'}
    <path d="M3 12h18M12 12V5" />
  {:else if type === 'keyhole'}
    <path d="M4 7l6 7.5A3 3 0 1 0 14 14.5L20 7A13 13 0 0 0 4 7Z" />
  {:else if type === 'sector'}
    <path d="M4 8l8 12 8-12A13 13 0 0 0 4 8Z" />
  {:else}
    <!-- Two sliders, because a custom zone has no fixed shape. -->
    <path d="M3 7h9M18 7h3M3 17h3M12 17h9" />
    <circle cx="15" cy="7" r="3" />
    <circle cx="9" cy="17" r="3" />
  {/if}
</svg>
