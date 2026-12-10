<script lang="ts">
  import type { Locale } from '#lib/protocol/generated/Locale.js';
  import type { InspectedAirspace, InspectionResult } from './inspection.svelte';

  import { resolve } from '$app/paths';

  import { m } from '#lib/paraglide/messages.js';
  import ResponsiveCard from '#lib/ResponsiveCard.svelte';

  type Props = { locale: Locale; result: InspectionResult<InspectedAirspace> };

  let { locale, result }: Props = $props();

  function airspaceName(airspace: InspectedAirspace): string {
    let name = airspace.name;
    return typeof name === 'string' && name !== '' ? name : m.unnamed_airspace();
  }

  function airspaceDetail(airspace: InspectedAirspace): string {
    let type = m.airspace_type_value({ type: airspace.type }, { locale });
    return airspace.icaoClass === 8
      ? type
      : `${type} · ${m.icao_class_value({ icaoClass: airspace.icaoClass }, { locale })}`;
  }
</script>

{#if result.type === 'loading'}
  <ResponsiveCard>
    <p class="empty-results">{m.loading_nearby_airspaces()}</p>
  </ResponsiveCard>
{:else if result.items.length === 0}
  <ResponsiveCard>
    <p class="empty-results">{m.no_nearby_airspaces()}</p>
  </ResponsiveCard>
{:else}
  <ResponsiveCard>
    <ul class="result-list">
      {#each result.items as airspace (airspace)}
        <li>
          <a href={resolve('/airspaces/[id]', { id: airspace.id })}>
            <span class="text">
              <span class="name">{airspaceName(airspace)}</span>
              <span class="detail">{airspaceDetail(airspace)}</span>
            </span>
            <span aria-hidden="true" class="i-mdi-chevron-right chevron"></span>
          </a>
        </li>
      {/each}
    </ul>
  </ResponsiveCard>
{/if}

<style>
  .result-list {
    box-sizing: border-box;
    display: grid;
    width: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li + li {
    border-block-start: 1px solid var(--color-separator);
  }

  li {
    min-width: 0;
  }

  a {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-width: 0;
    min-height: var(--target-flight);
    padding-block: var(--space-2);
    padding-inline: calc(var(--space-5) + var(--card-safe-area-start))
      calc(var(--space-4) + var(--card-safe-area-end));
    border: 0;
    border-radius: 0;
    color: var(--color-text);
    text-decoration: none;
    transition: background-color var(--duration-fast) var(--ease-standard);
  }

  a:active {
    background: var(--color-control-surface-pressed);
  }

  a:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .text {
    flex: 1 1 auto;
    min-width: 0;
    overflow: hidden;
  }

  .name,
  .detail {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name {
    font: var(--text-row-label);
  }

  .detail {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .chevron {
    flex: 0 0 auto;
    margin-inline-start: auto;
    color: var(--color-text-muted);
    font-size: 1.75rem;
    line-height: 1;
  }

  .empty-results {
    margin: 0;
    padding-block: var(--space-5);
    padding-inline: calc(var(--space-5) + var(--card-safe-area-start))
      calc(var(--space-5) + var(--card-safe-area-end));
    color: var(--color-text-muted);
    font: var(--text-body);
  }

  @media (prefers-reduced-motion: reduce) {
    a {
      transition: none;
    }
  }
</style>
