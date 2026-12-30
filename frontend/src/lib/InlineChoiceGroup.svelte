<script lang="ts" generics="Value extends string">
  import type { Snippet } from 'svelte';

  type Props = {
    name: string;
    legend: string;
    /** `beside` shows the legend as the label of a row, and `hidden` keeps it for screen readers only. */
    legendPosition?: 'above' | 'beside' | 'hidden';
    /** Shows a drawing of 1.75rem above the label of an option. */
    drawing?: Snippet<[Value]>;
    options: ReadonlyArray<{ value: Value; label: string }>;
    value: Value;
    disabled?: boolean;
    onChange: (value: Value) => void;
  };

  let {
    name,
    legend,
    legendPosition = 'above',
    drawing,
    options,
    value,
    disabled = false,
    onChange,
  }: Props = $props();
</script>

<fieldset class={legendPosition} {disabled}>
  <legend class={{ 'sr-only': legendPosition !== 'above' }}>{legend}</legend>
  <!-- Browsers do not place a visible legend beside the options. -->
  {#if legendPosition === 'beside'}<span class="row-label" aria-hidden="true">{legend}</span>{/if}
  <div class={['options', { tiles: drawing }]} style:--choice-count={options.length}>
    {#each options as option (option.value)}
      <label class={{ selected: option.value === value, drawn: drawing }}>
        <input
          type="radio"
          {name}
          value={option.value}
          checked={option.value === value}
          onchange={() => onChange(option.value)}
        />
        {@render drawing?.(option.value)}
        <span class="option-label">{option.label}</span>
      </label>
    {/each}
  </div>
</fieldset>

<style>
  fieldset {
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    margin: 0 var(--space-1) var(--space-2);
    padding: 0;
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  /* With large text, the options wrap below the label. */
  .beside {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }

  .beside .options {
    flex: 0 1 13.25rem;
    margin-inline-start: auto;
  }

  .row-label {
    flex: 1 1 5.5rem;
    min-width: 0;
    font: var(--text-row-label);
  }

  .options {
    display: grid;
    grid-template-columns: repeat(var(--choice-count), minmax(0, 1fr));
    gap: var(--space-2);
  }

  /* In a narrow panel or with large text, the options wrap, so that each label fits. */
  .tiles {
    grid-template-columns: repeat(auto-fit, minmax(4.5rem, 1fr));
  }

  label {
    position: relative;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: var(--target-min);
    padding-inline: var(--space-4);
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-control);
    background: var(--color-card-surface);
    box-shadow: inset 0 0 0 1px transparent;
    color: var(--color-text);
    font: var(--text-row-label);
    font-family: var(--font-numeric);
    font-weight: 500;
    cursor: pointer;
  }

  label.drawn {
    flex-direction: column;
    gap: var(--space-1);
    min-height: 4.25rem;
    padding: var(--space-1);
    font-size: 0.9375rem;
    line-height: 1.15;
    text-align: center;
  }

  .drawn :global(svg) {
    width: 1.75rem;
    height: 1.75rem;
  }

  label.selected {
    border-color: var(--color-action-primary-surface);
    box-shadow: inset 0 0 0 1px var(--color-action-primary-surface);
  }

  fieldset:disabled label {
    cursor: wait;
    opacity: 0.6;
  }

  label:active {
    background: var(--color-control-surface-pressed);
  }

  input {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    opacity: 0;
    pointer-events: none;
    clip-path: inset(50%);
  }

  input:focus-visible ~ .option-label::after {
    position: absolute;
    inset: -3px;
    border: 2px solid var(--color-focus-ring);
    border-radius: calc(var(--radius-control) + 2px);
    content: '';
  }
</style>
