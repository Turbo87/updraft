<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  type Props = Omit<HTMLInputAttributes, 'aria-describedby' | 'aria-invalid' | 'value'> & {
    label: string;
    /** Keeps the label for assistive technology only. */
    labelHidden?: boolean;
    /** Shows behind the text. */
    unit?: string;
    value?: string;
    hint?: string;
    error?: string;
  };

  const generatedId = $props.id();

  let {
    label,
    labelHidden = false,
    unit,
    value = $bindable(''),
    hint,
    error,
    id = generatedId,
    inputmode,
    disabled = false,
    class: className,
    ...attributes
  }: Props = $props();

  let descriptionId = $derived(`${id}-description`);
</script>

{#snippet input()}
  <input
    {...attributes}
    {id}
    {inputmode}
    {disabled}
    bind:value
    aria-describedby={hint || error ? descriptionId : undefined}
    aria-invalid={error ? 'true' : undefined}
    class={{ numeric: inputmode === 'numeric' || inputmode === 'decimal' }}
  />
{/snippet}

<label class={['text-field', { disabled }, className]}>
  <span class={labelHidden ? 'sr-only' : 'label'}>{label}</span>
  {#if unit}
    <span class={['with-unit', { invalid: error }]}>
      {@render input()}
      <span class="unit">{unit}</span>
    </span>
  {:else}
    {@render input()}
  {/if}
  {#if error}
    <span id={descriptionId} class="error" role="alert">
      <span aria-hidden="true" class="error-icon">
        <span class="i-mdi-alert-circle-outline"></span>
      </span>
      <span>{error}</span>
    </span>
  {:else if hint}
    <span id={descriptionId} class="hint">{hint}</span>
  {/if}
</label>

<style>
  .text-field {
    display: grid;
    gap: 0.375rem;
  }

  .label {
    color: var(--color-text-muted);
    font: var(--text-row-label);
  }

  input {
    box-sizing: border-box;
    width: 100%;
    height: var(--target-min);
    padding-inline: 0.875rem;
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-control);
    background: var(--color-screen-surface);
    color: var(--color-text);
    font: var(--text-input);
  }

  input.numeric {
    font-variant-numeric: tabular-nums;
  }

  input:focus-visible {
    border-color: var(--color-focus-ring);
    box-shadow: inset 0 0 0 1px var(--color-focus-ring);
  }

  input[aria-invalid='true'] {
    border-color: var(--color-action-destructive-surface);
    background: var(--color-danger-subtle-surface);
    box-shadow: inset 0 0 0 1px var(--color-action-destructive-surface);
  }

  .with-unit {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 0.375rem;
    height: var(--target-min);
    padding-inline: 0.625rem;
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-control);
    background: var(--color-screen-surface);
  }

  .with-unit:focus-within {
    border-color: var(--color-focus-ring);
    box-shadow: inset 0 0 0 1px var(--color-focus-ring);
  }

  .invalid {
    border-color: var(--color-action-destructive-surface);
    background: var(--color-danger-subtle-surface);
    box-shadow: inset 0 0 0 1px var(--color-action-destructive-surface);
  }

  .with-unit > input {
    flex: 1 1 0;
    min-width: 0;
    height: 100%;
    padding: 0;
    border: 0;
    outline: 0;
    background: transparent;
    box-shadow: none;
    text-align: end;
  }

  /* A parent can hide the unit when it shows the unit in another place. */
  .unit {
    display: var(--text-field-unit-display, inline);
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .hint,
  .error {
    font: var(--text-caption);
  }

  .hint {
    color: var(--color-text-muted);
  }

  .error {
    display: flex;
    align-items: flex-start;
    gap: 0.375rem;
    color: var(--color-error-text);
    font-weight: 500;
  }

  .error-icon {
    display: inline-grid;
    flex: 0 0 auto;
    block-size: 1.5em;
    place-items: center;
  }

  .error-icon > span {
    font-size: 1.125em;
    line-height: 1;
  }

  .disabled .label {
    color: var(--color-disabled-text);
  }

  input:disabled {
    border-color: var(--color-border);
    background: var(--color-disabled-surface);
    box-shadow: none;
    color: var(--color-disabled-text);
    cursor: not-allowed;
  }
</style>
