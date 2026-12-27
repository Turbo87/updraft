<!--
@component
The receiver of a traffic position as an icon, with the age of the position.

A direct target reports each second, so it shows its age only while it is stale. A stale target has
the caution color and a crossed-out icon.

The icon for direct reception is neutral, because the FLARM logo is a trademark.
-->

<script lang="ts">
  import type { Locale } from '#lib/protocol/generated/Locale.js';
  import type { TrafficSource } from '#lib/protocol/generated/TrafficSource.js';

  import { formatAge } from '#lib/age.js';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    source: TrafficSource;
    stale: boolean;
    /** `null` shows no age. */
    ageSeconds: number | null;
    locale: Locale;
  };

  let { source, stale, ageSeconds, locale }: Props = $props();

  const ICONS = {
    direct: { current: 'i-mdi-access-point', stale: 'i-mdi-access-point-off' },
    ogn: { current: 'i-mdi-cloud', stale: 'i-mdi-cloud-off' },
  } satisfies Record<TrafficSource, { current: string; stale: string }>;

  const label = $derived.by(() => {
    let name = source === 'ogn' ? 'WeGlide Live' : m.traffic_source_direct({}, { locale });
    return stale ? `${name}, ${m.stale_value({}, { locale })}` : name;
  });
</script>

<span class={['receiver', { stale }]}>
  <span class={['icon', ICONS[source][stale ? 'stale' : 'current']]} role="img" aria-label={label}
  ></span>
  {#if ageSeconds !== null && (source === 'ogn' || stale)}{formatAge(ageSeconds)}{/if}
</span>

<style>
  .receiver {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: var(--space-1);
    color: var(--color-text-muted);
    font: 500 0.9375rem / 1.3 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .icon {
    width: 1.125rem;
    height: 1.125rem;
  }

  .stale {
    color: var(--color-caution-text);
    font-weight: 700;
  }
</style>
