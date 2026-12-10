<script lang="ts">
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /** The distance and the true bearing from the ownship, or `null` without a GPS position. */
    relation: {
      distance: { value: string; unit: string };
      /** The bearing in whole degrees. */
      bearing: string;
    } | null;
    /** Shows one 48-pixel row without labels, while the list is scrolled. */
    compact: boolean;
    onClose: () => void;
  };

  let { relation, compact, onClose }: Props = $props();
</script>

<header class:compact>
  {#if relation}
    <div class="values">
      <p class="primary">
        <span class="label">{m.distance_label()}</span>
        <span class="value">
          {relation.distance.value}<span class="unit">{relation.distance.unit}</span>
        </span>
      </p>
      <p class="secondary">
        <span class="sr-only">{m.bearing_label()}</span>
        {relation.bearing}°
      </p>
    </div>
  {:else}
    <p class="notice">{m.nearby_position_unavailable()}</p>
  {/if}
  <IconButton icon="i-mdi-close" label={m.back_to_map()} variant="plain" onclick={onClose} />
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0 var(--space-2) var(--space-2) var(--space-4);
    transition: padding var(--duration-base) var(--ease-standard);
  }

  /* The close button sets the height of the compact header. */
  header.compact {
    padding-bottom: 0;
  }

  p {
    margin: 0;
  }

  .values {
    display: flex;
    flex: 1;
    align-items: flex-end;
    gap: var(--space-4);
    min-width: 0;
  }

  .primary {
    display: flex;
    flex-direction: column;
  }

  .label {
    max-height: 1.2em;
    overflow: hidden;
    color: var(--color-text-muted);
    font: 700 0.6875rem / 1.2 var(--font-ui);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    transition:
      max-height var(--duration-base) var(--ease-standard),
      opacity var(--duration-base) var(--ease-standard);
  }

  .compact .label {
    max-height: 0;
    opacity: 0;
  }

  .value {
    font: var(--text-value-md);
    font-variant-numeric: tabular-nums;
    transition: font-size var(--duration-base) var(--ease-standard);
  }

  .compact .value {
    font-size: 1.5rem;
  }

  .unit {
    margin-inline-start: 3px;
    color: var(--color-text-muted);
    font-size: 0.5em;
    font-weight: 600;
  }

  .secondary {
    margin-inline-start: auto;
    padding-bottom: 2px;
    color: var(--color-text-muted);
    font: 600 0.9375rem / 1.25 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    transition: font-size var(--duration-base) var(--ease-standard);
  }

  .compact .secondary {
    font-size: 0.8125rem;
  }

  .notice {
    flex: 1;
    min-width: 0;
    color: var(--color-text-muted);
    font: var(--text-caption);
  }
</style>
