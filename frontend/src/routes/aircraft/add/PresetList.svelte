<script lang="ts">
  import type { AircraftPreset } from '#lib/protocol/generated/AircraftPreset.js';
  import type { AircraftPresetFamily } from '#lib/protocol/generated/AircraftPresetFamily.js';

  import { SvelteSet } from 'svelte/reactivity';

  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import TextField from '#lib/TextField.svelte';
  import { comparisonKey } from '../comparison-key.js';
  import { configurationNames } from './configuration-names.js';
  import { searchPresets } from './preset-search.js';

  type Props = {
    families: AircraftPresetFamily[];
    search: string;
    onSelect: (preset: AircraftPreset) => void;
  };

  let { families, search = $bindable(), onSelect }: Props = $props();

  const opened = new SvelteSet<string>();
  let results = $derived(searchPresets(families, search));
  let searching = $derived(comparisonKey(search) !== '');
</script>

{#snippet row(preset: AircraftPreset, nested: boolean)}
  {let detail = $derived(configurationNames(preset))}
  <button type="button" class={{ nested }} onclick={() => onSelect(preset)}>
    <span class="text">
      <strong>{preset.name}</strong>
      {#if detail}<span>{detail}</span>{/if}
    </span>
    <span aria-hidden="true" class="icon i-mdi-chevron-right"></span>
  </button>
{/snippet}

<!-- One row for each family. A family with several variants opens in place. -->
<div class="presets">
  <TextField
    label={m.aircraft_type_search()}
    type="search"
    autocomplete="off"
    enterkeyhint="search"
    spellcheck={false}
    bind:value={search}
  />
  {#if results.length > 0}
    <Card responsive>
      <ul>
        {#each results as family (family.name)}
          {let [first, ...others] = $derived(family.presets)}
          <li>
            {#if first && others.length === 0}
              {@render row(first, false)}
            {:else}
              {let open = $derived(searching || opened.has(family.name))}
              <button
                type="button"
                aria-expanded={open}
                onclick={() => {
                  if (!opened.delete(family.name)) opened.add(family.name);
                }}
              >
                <span class="text">
                  <strong>{family.name}</strong>
                  <span>{m.aircraft_variants({ count: family.presets.length })}</span>
                </span>
                <span
                  aria-hidden="true"
                  class={['icon', open ? 'i-mdi-chevron-up' : 'i-mdi-chevron-down']}
                ></span>
              </button>
              {#if open}
                <div class="variants">
                  {#each family.presets as preset (preset.id)}{@render row(preset, true)}{/each}
                </div>
              {/if}
            {/if}
          </li>
        {/each}
      </ul>
    </Card>
  {:else}
    <p role="status">{m.aircraft_type_search_empty({ search: search.trim() })}</p>
  {/if}
</div>

<style>
  .presets {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li + li {
    border-block-start: 1px solid var(--color-separator);
  }

  button {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: var(--target-flight);
    padding: var(--space-2) calc(var(--space-4) + var(--card-safe-area-end, 0px)) var(--space-2)
      calc(var(--space-5) + var(--card-safe-area-start, 0px));
    border: 0;
    background: transparent;
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
  }

  button:active {
    background: var(--color-control-surface-pressed);
  }

  button:focus-visible {
    outline-offset: -3px;
  }

  .variants {
    background: var(--color-normal-surface);
  }

  .nested {
    padding-inline-start: calc(var(--space-8) + var(--space-2) + var(--card-safe-area-start, 0px));
  }

  .text {
    display: grid;
    flex: 1 1 auto;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  strong {
    font: 700 1.25rem / 1.25 var(--font-numeric);
  }

  .text span {
    color: var(--color-text-muted);
    font: 500 1rem / 1.3 var(--font-ui);
  }

  .icon {
    flex: 0 0 auto;
    color: var(--color-text-muted);
    font-size: 1.75rem;
  }

  p {
    margin: 0;
    font: var(--text-row-label);
    overflow-wrap: anywhere;
  }
</style>
