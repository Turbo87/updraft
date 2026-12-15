<!--
@component
A row of minus and plus buttons that change a value in steps. The larger sign
belongs to the larger step.
-->

<script lang="ts">
  type Props = {
    /** The change for each button, from the largest decrease to the largest increase. */
    steps: number[];
    /** Returns the accessible name of a button. */
    label: (step: number) => string;
    /** The lowest value is reached, so no button decreases it. */
    atMin: boolean;
    /** The highest value is reached, so no button increases it. */
    atMax: boolean;
    onStep: (step: number) => void;
  };

  let { steps, label, atMin, atMax, onStep }: Props = $props();

  const largest = $derived(Math.max(...steps));
</script>

<div class="steps">
  {#each steps as step (step)}
    <button
      type="button"
      aria-label={label(step)}
      disabled={step > 0 ? atMax : atMin}
      onclick={() => onStep(step)}
    >
      <span
        aria-hidden="true"
        class={[
          step > 0 ? 'i-mdi-plus-thick' : 'i-mdi-minus-thick',
          { large: Math.abs(step) === largest },
        ]}
      ></span>
    </button>
  {/each}
</div>

<style>
  .steps {
    display: grid;
    grid-auto-columns: minmax(0, 1fr);
    grid-auto-flow: column;
    overflow: hidden;
    border-radius: var(--radius-control);
    background: var(--color-control-surface-raised);
  }

  button {
    display: grid;
    place-items: center;
    height: 4rem;
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-text);
    cursor: pointer;
    /* Fast taps must not zoom the page. */
    touch-action: manipulation;
  }

  button + button {
    border-inline-start: 1px solid light-dark(var(--color-slate-400), var(--color-slate-500));
  }

  button:active:not(:disabled) {
    background: var(--color-action-secondary-surface-pressed);
  }

  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -3px;
  }

  button:disabled {
    cursor: not-allowed;
  }

  button:disabled span {
    opacity: 0.35;
  }

  button span {
    font-size: 1.125rem;
  }

  button .large {
    font-size: 2rem;
  }

  /* The layout of a phone in landscape has little height. */
  @media (orientation: landscape) and (max-height: 36rem) {
    button {
      height: 3.5rem;
    }
  }
</style>
