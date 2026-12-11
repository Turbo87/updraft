<script lang="ts">
  import type { Locale } from '#lib/protocol/generated/Locale.js';

  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /** The ICAO class value. An unclassified airspace shows no badge. */
    icaoClass: number;
    locale: Locale;
  };

  /** The letters of the ICAO class values 0 to 6. An unclassified airspace has no letter. */
  const CLASS_LETTERS = 'ABCDEFG';

  let { icaoClass, locale }: Props = $props();

  const letter = $derived(CLASS_LETTERS[icaoClass]);
</script>

{#if letter}
  <span class="badge">
    <span aria-hidden="true">{letter}</span>
    <span class="sr-only">{m.icao_class_value({ icaoClass }, { locale })}</span>
  </span>
{/if}

<style>
  .badge {
    display: inline-block;
    flex: none;
    min-width: 1.5em;
    padding: 0.25em;
    border-radius: 0.25em;
    background: var(--color-text-muted);
    color: var(--color-card-surface);
    font: 700 0.8125em / 1 var(--font-numeric);
    text-align: center;
    text-box: trim-both cap alphabetic;
  }
</style>
