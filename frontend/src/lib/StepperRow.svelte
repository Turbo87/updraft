<!--
@component
A row of a list with a value and with a button on each side that changes it.
-->

<script lang="ts">
  import type { Snippet } from 'svelte';

  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    label: string;
    detail?: string;
    /**
     * The change for one tap with its unit, for the names of the buttons. Without it, the names do not
     * tell the change, for example because it depends on the value.
     */
    step?: string;
    /** The lowest value is reached. */
    atMin: boolean;
    /** The highest value is reached. */
    atMax?: boolean;
    /** Tells whether the last change failed. */
    failed: boolean;
    onDecrease: () => void;
    onIncrease: () => void;
    /** Shows the value. */
    children: Snippet;
  };

  let {
    label,
    detail,
    step,
    atMin,
    atMax = false,
    failed,
    onDecrease,
    onIncrease,
    children,
  }: Props = $props();
</script>

<div class="row">
  <span class="label">
    {label}
    {#if detail}<small>{detail}</small>{/if}
  </span>
  <div class="controls">
    <button
      type="button"
      aria-label={step ? m.value_decrease({ name: label, step }) : m.value_lower({ name: label })}
      disabled={atMin}
      onclick={onDecrease}
    >
      <span aria-hidden="true" class="i-mdi-minus-thick"></span>
    </button>
    {@render children()}
    <button
      type="button"
      aria-label={step ? m.value_increase({ name: label, step }) : m.value_raise({ name: label })}
      disabled={atMax}
      onclick={onIncrease}
    >
      <span aria-hidden="true" class="i-mdi-plus-thick"></span>
    </button>
  </div>
  {#if failed}<p role="alert">{m.change_failed()}</p>{/if}
</div>

<style>
  /* With large text, the controls wrap below the label. */
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-5);
  }

  .label {
    flex: 1 1 5.5rem;
    min-width: 0;
    font: var(--text-row-label);
  }

  small {
    display: block;
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  .controls {
    display: flex;
    flex: 0 1 auto;
    align-items: flex-start;
    gap: var(--space-2);
    margin-inline-start: auto;
  }

  button {
    display: grid;
    flex: 0 0 auto;
    place-items: center;
    width: var(--target-min);
    height: var(--target-min);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: var(--color-action-secondary-surface);
    color: var(--color-action-secondary-text);
    font-size: 1.25rem;
    cursor: pointer;
    /* Fast taps must not zoom the page. */
    touch-action: manipulation;
  }

  button:active:not(:disabled) {
    background: var(--color-action-secondary-surface-pressed);
  }

  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  button:disabled {
    cursor: not-allowed;
  }

  button:disabled span {
    opacity: 0.35;
  }

  p {
    flex: 1 0 100%;
    margin: 0;
    color: var(--color-error-text);
    font: var(--text-caption);
  }
</style>
