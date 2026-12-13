<script lang="ts">
  import type { AirspaceFeature } from '#lib/airspace.js';
  import type { Locale } from '#lib/protocol/generated/Locale.js';

  import AirspaceClassBadge from '#lib/AirspaceClassBadge.svelte';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatAirspaceType } from './airspace-format';

  type Props = {
    /** The airspace, or `undefined` while it is not available. */
    airspace: AirspaceFeature | undefined;
    locale: Locale;
    /** Shows only the name, while the details are scrolled. */
    compact: boolean;
    /** Returns to the list. `undefined` hides the button. */
    onBack: (() => void) | undefined;
    onClose: () => void;
  };

  let { airspace, locale, compact, onBack, onClose }: Props = $props();

  const properties = $derived(airspace?.properties);
</script>

<header class:compact class:with-back={onBack}>
  {#if onBack}
    <IconButton
      icon="i-mdi-arrow-left"
      label={m.airspace_back()}
      variant="plain"
      onclick={onBack}
    />
  {/if}
  <div class="identity">
    <h1>{properties ? properties.name || m.unnamed_airspace() : m.airspace_label()}</h1>
    {#if properties && !compact}
      <p>
        <AirspaceClassBadge icaoClass={properties.icaoClass} {locale} />
        <span class="type">{formatAirspaceType(properties.type, locale)}</span>
      </p>
    {/if}
  </div>
  <IconButton icon="i-mdi-close" label={m.back_to_map()} variant="plain" onclick={onClose} />
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding: 0 var(--space-2) var(--space-2) var(--space-4);
    transition: padding var(--duration-base) var(--ease-standard);
  }

  header.with-back {
    padding-inline-start: var(--space-1);
  }

  /* The close button sets the height of the compact header. */
  header.compact {
    padding-bottom: 0;
  }

  .identity {
    flex: 1;
    min-width: 0;
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    overflow: hidden;
    font: var(--text-row-label);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    /* Keeps the full line height, because `text-box` trims the text to its cap height. */
    min-height: 1lh;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .type {
    min-width: 0;
    /* Does not cut off descenders, which `text-box` leaves outside the box. */
    overflow: clip visible;
    text-box: trim-both cap alphabetic;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
