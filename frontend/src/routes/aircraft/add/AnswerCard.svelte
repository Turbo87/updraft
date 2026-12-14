<script lang="ts">
  import AircraftDatabaseValue from '../AircraftDatabaseValue.svelte';

  type Props = {
    label: string;
    detail?: string;
    /** Marks the detail as a value from the aircraft database. */
    detailFromDatabase?: boolean;
    onclick: () => void;
    /** `next` answers the question at once. `check` permits several answers. */
    kind?: 'next' | 'check';
    selected?: boolean;
    primary?: boolean;
    disabled?: boolean;
  };

  let {
    label,
    detail,
    detailFromDatabase = false,
    onclick,
    kind = 'next',
    selected = false,
    primary = false,
    disabled = false,
  }: Props = $props();
</script>

<button
  type="button"
  role={kind === 'check' ? 'checkbox' : undefined}
  aria-checked={kind === 'check' ? selected : undefined}
  aria-current={kind === 'next' && selected ? 'true' : undefined}
  class={{ selected, primary }}
  {disabled}
  {onclick}
>
  {#if kind === 'check'}
    <span
      aria-hidden="true"
      class={['icon', selected ? 'i-mdi-checkbox-marked' : 'i-mdi-checkbox-blank-outline']}
    ></span>
  {/if}
  <span class="text">
    <strong>{label}</strong>
    {#if detail}
      <span>
        {#if detailFromDatabase}<AircraftDatabaseValue value={detail} />{:else}{detail}{/if}
      </span>
    {/if}
  </span>
  {#if kind === 'next'}
    <span aria-hidden="true" class="icon i-mdi-arrow-right"></span>
  {/if}
</button>

<style>
  button {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: 5rem;
    padding: var(--space-3) var(--space-4) var(--space-3) var(--space-5);
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-card);
    background: var(--color-card-surface);
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
  }

  button:active {
    background: var(--color-control-surface-pressed);
  }

  button:disabled {
    opacity: 0.45;
    cursor: wait;
  }

  .selected {
    border-color: var(--color-action-primary-surface);
    background: light-dark(var(--color-blue-100), var(--color-blue-950));
    box-shadow: inset 0 0 0 1px var(--color-action-primary-surface);
  }

  .primary,
  .primary:active {
    border-color: transparent;
    background: var(--color-action-primary-surface);
    color: var(--color-action-primary-text);
  }

  .icon {
    flex: 0 0 auto;
    color: var(--color-text-muted);
    font-size: 1.75rem;
  }

  .selected .icon {
    color: var(--color-link);
  }

  .primary .icon {
    color: inherit;
  }

  .text {
    display: grid;
    flex: 1;
    gap: 0.125rem;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  strong {
    font: 700 1.625rem / 1.15 var(--font-numeric);
  }

  .text span {
    font: var(--text-row-detail);
  }
</style>
