<script lang="ts">
  import type { AirspaceFrequency, AirspaceTransponderSetting } from '#lib/airspace.js';

  import { findPrimary } from '#lib/airspace.js';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    frequencies?: AirspaceFrequency[];
    transponderSettings?: AirspaceTransponderSetting[];
  };

  let { frequencies, transponderSettings }: Props = $props();

  /** The number of other frequencies that the box lists before "+N more". */
  const INLINE_LIMIT = 2;

  const frequency = $derived(findPrimary(frequencies));
  const others = $derived(frequencies?.filter((candidate) => candidate !== frequency) ?? []);
  const transponder = $derived(findPrimary(transponderSettings));
</script>

{#snippet unavailable()}
  <dd class="value unavailable">
    <span aria-hidden="true">–</span>
    <span class="sr-only">{m.unavailable_value()}</span>
  </dd>
{/snippet}

<dl>
  <div class="frequency">
    <dt>{frequency?.name || m.frequency_label()}</dt>
    {#if frequency}
      <dd class="value">{frequency.value} <span class="unit">MHz</span></dd>
    {:else}
      {@render unavailable()}
    {/if}
    {#each others.slice(0, INLINE_LIMIT) as other (other)}
      <dd class="other"><span class="numeric">{other.value}</span> {other.name}</dd>
    {/each}
    {#if others.length > INLINE_LIMIT}
      <dd class="other more">
        {m.airspace_more_frequencies({ count: others.length - INLINE_LIMIT })}
      </dd>
    {/if}
  </div>
  <div class="squawk">
    <dt>{m.squawk_label()}</dt>
    {#if transponder}
      <dd class="value">{transponder.code}</dd>
    {:else}
      {@render unavailable()}
    {/if}
  </div>
</dl>

<style>
  dl,
  dd {
    margin: 0;
  }

  dl {
    display: flex;
    border-radius: var(--radius-card);
    background: var(--color-control-surface-raised);
  }

  dl > div {
    min-width: 0;
    padding: var(--space-2) var(--space-3);
  }

  .frequency {
    flex: 1;
  }

  .squawk {
    flex: 0 0 6.5rem;
    border-inline-start: 2px solid var(--color-card-surface);
  }

  dt,
  .other {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  dt {
    color: var(--color-text-muted);
    font: 700 0.8125rem / 1.3 var(--font-ui);
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .value {
    color: var(--color-value-text);
    font: var(--text-value-md);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .unit {
    font-size: 0.5em;
    font-weight: 600;
  }

  .unit,
  .unavailable,
  .more {
    color: var(--color-text-muted);
  }

  .other {
    font: 500 0.875rem / 1.3 var(--font-ui);
  }

  .numeric {
    font-family: var(--font-numeric);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }
</style>
