<script lang="ts">
  import Button from '#lib/Button.svelte';
  import AircraftDatabaseValue from './AircraftDatabaseValue.svelte';

  type Props = {
    /** The values from the aircraft database. */
    values: string[];
    /** The value in the field. */
    selected?: string;
    onSelect: (value: string) => void;
  };

  let { values, selected, onSelect }: Props = $props();
</script>

{#if values.length > 0}
  <div class="suggestions">
    {#each values as value (value)}
      <Button
        variant="secondary"
        aria-pressed={selected === undefined ? undefined : value === selected}
        onclick={() => onSelect(value)}
      >
        <AircraftDatabaseValue {value} />
      </Button>
    {/each}
  </div>
{/if}

<style>
  .suggestions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  /* The round shape separates the suggestions from the answers to a question. */
  .suggestions > :global(button) {
    max-width: 100%;
    height: auto;
    min-height: var(--target-min);
    border-radius: calc(var(--target-min) / 2);
    overflow-wrap: anywhere;
  }

  .suggestions > :global(button[aria-pressed='true']) {
    background: light-dark(var(--color-blue-100), var(--color-blue-950));
    box-shadow: inset 0 0 0 2px var(--color-action-primary-surface);
  }
</style>
