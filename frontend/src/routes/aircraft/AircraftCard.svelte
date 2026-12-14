<script lang="ts">
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';

  import { resolve } from '$app/paths';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import { m } from '#lib/paraglide/messages.js';
  import Nameplate from './Nameplate.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    /** The ID of the active configuration, or `null` for another aircraft than the active one. */
    activeConfigurationId: string | null;
    onSelect: (configurationId: string) => void;
  };

  let { aircraft, activeConfigurationId, onSelect }: Props = $props();

  let active = $derived(activeConfigurationId !== null);
  let registration = $derived(aircraftRegistration(aircraft));
  let hasChoice = $derived(aircraft.configurations.length > 1);

  function configurationName(configuration: PublishedAircraftConfiguration): string {
    return configuration.name ?? configuration.presetConfigurationId;
  }
</script>

<div role="group" aria-label={registration} aria-current={active || undefined} class={{ active }}>
  <div class="head">
    <Nameplate {aircraft} {active} />
    <a
      href={resolve('/aircraft/[id]', { id: aircraft.id })}
      aria-label={m.edit_aircraft({ registration })}
    >
      <span aria-hidden="true" class="i-mdi-pencil"></span>
    </a>
  </div>
  {#if hasChoice}
    <div class="configurations">
      {#each aircraft.configurations as configuration (configuration.id)}
        {@const name = configurationName(configuration)}
        {@const selected = configuration.id === activeConfigurationId}
        <button
          type="button"
          class={{ long: name.length > 14 }}
          aria-pressed={selected}
          aria-label={m.fly_aircraft_configuration({ registration, configuration: name })}
          onclick={() => onSelect(configuration.id)}
        >
          {#if selected}<span aria-hidden="true" class="i-mdi-check-bold"></span>{/if}
          {name}
        </button>
      {/each}
    </div>
  {:else}
    {@const label = active ? m.active_aircraft() : m.fly_this_aircraft()}
    {#each aircraft.configurations as configuration (configuration.id)}
      <div class="configurations">
        <button
          type="button"
          aria-pressed={active}
          aria-label={`${label}: ${registration}`}
          onclick={() => onSelect(configuration.id)}
        >
          {#if active}<span aria-hidden="true" class="i-mdi-check-bold"></span>{/if}
          {label}
        </button>
      </div>
    {/each}
  {/if}
</div>

<style>
  [role='group'] {
    padding: var(--space-4);
    border-radius: var(--radius-card);
    background: var(--color-card-surface);
    box-shadow: var(--shadow-card);
  }

  .active {
    background: light-dark(var(--color-blue-800), var(--color-blue-900));
  }

  .head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  a {
    display: inline-flex;
    flex: 0 0 auto;
    align-items: center;
    justify-content: center;
    width: var(--target-flight);
    height: var(--target-flight);
    border-radius: var(--radius-control);
    color: var(--color-text-muted);
    font-size: 1.625rem;
    text-decoration: none;
  }

  a:active {
    background: var(--color-control-surface-pressed);
  }

  .active a {
    color: var(--color-white);
  }

  .active a:active {
    background: var(--color-blue-700);
  }

  /* Two short names share a row, unless the text is large. */
  .configurations {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin-block-start: var(--space-4);
  }

  button {
    display: flex;
    flex: 1 1 max(50% - var(--space-3), 7rem);
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-3);
    border: 2px solid var(--color-border-strong);
    border-radius: var(--radius-control);
    background: none;
    color: var(--color-text);
    font: var(--text-row-label);
    cursor: pointer;
  }

  .long {
    flex-basis: 100%;
  }

  button:active {
    background: var(--color-control-surface-pressed);
  }

  .active button {
    border-color: var(--color-blue-300);
    color: var(--color-white);
  }

  .active button:active {
    background: var(--color-blue-700);
  }

  .active button[aria-pressed='true'] {
    border-color: var(--color-white);
    background: var(--color-white);
    color: var(--color-blue-900);
  }

  .active :is(a, button):focus-visible {
    outline-color: var(--color-white);
  }
</style>
