<!--
@component
The action bar of the area details. It makes the target of the area manual or automatic. The arrows open the details of
the previous and of the next area, and do not change the next point of the task.

The buttons ignore taps while `tapLock` is locked, and lock it with each tap.
-->

<script lang="ts">
  import type { TapLock } from '#lib/tap-lock.js';

  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /** Whether the target is manual. */
    manual: boolean;
    /** Whether the switch must have no effect. */
    disabled?: boolean;
    tapLock: TapLock;
    /** Fixes the target at its present place, or makes it automatic again. */
    onManualChange: (manual: boolean) => void;
    /** Opens the previous area, or `undefined` without one that has a target. */
    onPrevious: (() => void) | undefined;
    /** Opens the next area, or `undefined` without one. */
    onNext: (() => void) | undefined;
  };

  let { manual, disabled = false, tapLock, onManualChange, onPrevious, onNext }: Props = $props();

  function tap(event: MouseEvent, action: (() => void) | undefined) {
    if (tapLock.ignores(event)) return;
    tapLock.lock();
    action?.();
  }

  function change(event: MouseEvent, value: boolean) {
    if (value !== manual) tap(event, () => onManualChange(value));
  }
</script>

<div class="bar">
  <div class="actions">
    <IconButton
      icon="i-mdi-chevron-left"
      label={m.task_previous_area()}
      disabled={!onPrevious}
      onclick={(event) => tap(event, onPrevious)}
    />
    <div class="mode" role="group" aria-label={m.task_target()}>
      <button
        type="button"
        aria-pressed={!manual}
        {disabled}
        onclick={(event) => change(event, false)}
      >
        <span class="i-mdi-lock-open-variant-outline" aria-hidden="true"></span>
        {m.task_target_automatic()}
      </button>
      <button
        type="button"
        aria-pressed={manual}
        {disabled}
        onclick={(event) => change(event, true)}
      >
        <span class="i-mdi-lock" aria-hidden="true"></span>
        {m.task_target_fixed()}
      </button>
    </div>
    <IconButton
      icon="i-mdi-chevron-right"
      label={m.task_next_area()}
      disabled={!onNext}
      onclick={(event) => tap(event, onNext)}
    />
  </div>
</div>

<style>
  .bar {
    container-type: inline-size;
  }

  .actions {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-2);
  }

  /* In the side panel of a small phone, the switch has its own row. */
  @container (max-width: 20rem) {
    .actions {
      grid-template-columns: 1fr auto auto;
    }

    .mode {
      grid-row: 2;
      grid-column: 1 / -1;
    }

    .actions > :global(button:first-child) {
      grid-column: 2;
    }
  }

  .actions > :global(button) {
    font-size: 1.75rem;
  }

  .mode {
    display: flex;
    padding: 4px;
    border-radius: var(--radius-control);
    background: var(--color-control-surface-raised);
  }

  .mode button {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    flex: 1 1 auto;
    height: var(--target-min);
    /* The German texts fit in one row on a phone with a width of 360 px. */
    padding: 0 6px;
    border: 0;
    border-radius: calc(var(--radius-control) - 2px);
    background: transparent;
    color: var(--color-text-muted);
    font: var(--text-button);
    cursor: pointer;
    touch-action: manipulation;
  }

  .mode button[aria-pressed='true'] {
    background: var(--color-card-surface);
    box-shadow: 0 1px 3px rgb(0 0 0 / 25%);
    color: var(--color-text);
  }

  .mode button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  .mode button:disabled {
    cursor: not-allowed;
    opacity: 0.5;
  }

  .mode span {
    flex: none;
    width: 1em;
    font-size: 1.375rem;
  }
</style>
