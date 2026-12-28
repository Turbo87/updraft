<!--
@component
Asks the pilot on the map whether the last start begins the task.

The bar ignores taps for 600 ms after it opens, after each tap, and after each new start. A tap for the
earlier start then does not accept the new one, and a second tap in turbulence has no effect. The time of
the tap counts, also when a slow phone handles the tap later.
-->

<script lang="ts">
  import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';

  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';

  type Props = {
    start: TaskTime;
    /** The last start can change, so a tap must have no effect. */
    disabled?: boolean;
    /** Rejects if the start did not change. */
    onAccept: () => Promise<unknown>;
    /** Hides the bar until the next start. Rejects if this failed. */
    onIgnore: () => Promise<unknown>;
  };

  let { start, disabled = false, onAccept, onIgnore }: Props = $props();

  /** The time for which the bar ignores taps, in milliseconds. */
  const TAP_LOCK_MS = 600;

  let lockedUntil = 0;
  let failed = $state(false);

  const milliseconds = $derived(start.unixMilliseconds);
  const time = $derived(
    new Intl.DateTimeFormat(getLocale(), { timeStyle: 'medium' }).format(milliseconds),
  );

  function lock() {
    lockedUntil = performance.now() + TAP_LOCK_MS;
  }

  async function tap({ timeStamp }: MouseEvent, action: () => Promise<unknown>) {
    if (timeStamp < lockedUntil) return;
    lock();
    failed = false;
    try {
      await action();
    } catch {
      failed = true;
    }
  }

  $effect(() => {
    void milliseconds;
    lock();
    failed = false;
  });
</script>

<div class="bar" role="group" aria-label={m.task_start_detected()}>
  <p class="start" role="status">{m.task_start_detected()} <strong>{time}</strong></p>
  <div class="actions">
    <Button size="large" variant="secondary" {disabled} onclick={(event) => tap(event, onIgnore)}>
      {m.task_start_ignore()}
    </Button>
    <Button size="large" {disabled} onclick={(event) => tap(event, onAccept)}>
      {m.task_start_accept()}
    </Button>
  </div>
  {#if failed}<p class="error" role="alert">{m.task_failed()}</p>{/if}
</div>

<style>
  /*
    The text and the buttons are in one row when there is space for both. The sizes follow large text only
    up to a limit, because the bar must not cover the target bar and the Main Menu control.
  */
  .bar {
    container-type: inline-size;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    box-sizing: border-box;
    width: 100%;
    max-width: 34rem;
    padding: 12px;
    border-radius: var(--radius-card);
    background: var(--color-map-overlay-surface);
    box-shadow: var(--shadow-overlay);
    color: var(--color-map-overlay-text);
    user-select: none;
  }

  p {
    margin: 0;
  }

  .start {
    display: flex;
    flex: 1 0 auto;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 0 8px;
    max-width: 100%;
    font: 600 min(1.125rem, 24px, 7.5cqi) / 1.2 var(--font-ui);
  }

  strong {
    font: 700 min(1.625rem, 32px, 12cqi) / 1.1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .actions {
    display: grid;
    flex: 1 1 240px;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  .actions > :global(button) {
    height: min(var(--button-height-flight), 64px);
    padding-inline: 4px;
    font-size: min(1.125rem, 24px, 7.5cqi);
  }

  .error {
    flex-basis: 100%;
    color: var(--color-error-text);
    font: var(--text-caption);
  }
</style>
