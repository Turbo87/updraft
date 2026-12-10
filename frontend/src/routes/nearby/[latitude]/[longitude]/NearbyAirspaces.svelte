<script lang="ts">
  import type { Locale } from '#lib/protocol/generated/Locale.js';
  import type { InspectedAirspace } from './inspection.svelte';

  import { resolve } from '$app/paths';

  import { m } from '#lib/paraglide/messages.js';

  type Props = { locale: Locale; items: InspectedAirspace[] };

  let { locale, items }: Props = $props();

  function airspaceName({ properties }: InspectedAirspace): string {
    let name = properties.name;
    return typeof name === 'string' && name !== '' ? name : m.unnamed_airspace();
  }

  function airspaceDetail({ properties }: InspectedAirspace): string {
    let type = m.airspace_type_value({ type: properties.type }, { locale });
    return properties.icaoClass === 8
      ? type
      : `${type} · ${m.icao_class_value({ icaoClass: properties.icaoClass }, { locale })}`;
  }
</script>

<ul class="result-list">
  {#each items as airspace (airspace)}
    <li>
      <a href={resolve('/airspaces/[id]', { id: airspace.properties.id })}>
        <span class="text">
          <span class="name">{airspaceName(airspace)}</span>
          <span class="detail">{airspaceDetail(airspace)}</span>
        </span>
        <span aria-hidden="true" class="i-mdi-chevron-right chevron"></span>
      </a>
    </li>
  {/each}
</ul>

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
    padding-inline: var(--space-4);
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

  @media (prefers-reduced-motion: reduce) {
    a {
      transition: none;
    }
  }
</style>
