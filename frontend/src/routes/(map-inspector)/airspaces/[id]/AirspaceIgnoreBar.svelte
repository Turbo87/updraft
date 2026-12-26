<!--
@component
The action bar that ignores the warnings of an airspace for some time.

The bar ignores taps for 600 ms after it opens, after each tap, and after each
change of `ignored`. An accidental second tap in turbulence then has no effect.
The time of the tap counts, also when a slow phone handles the tap later.
-->

<script module lang="ts">
  /** A time for which the pilot can ignore the warnings of an airspace. */
  export type IgnoreDuration = '5min' | 'today' | 'always';

  /** Tells how long the warnings of an airspace are ignored. */
  export type IgnoredWarnings =
    { duration: '5min'; until: Date } | { duration: 'today' } | { duration: 'always' };
</script>

<script lang="ts">
  import type { Locale } from '#lib/protocol/generated/Locale.js';

  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /** `null` if the warnings are not ignored. */
    ignored?: IgnoredWarnings | null;
    disabled?: boolean;
    locale: Locale;
    onIgnore?: (duration: IgnoreDuration) => void;
    /** Shows the warnings again. */
    onUndo?: () => void;
  };

  let { ignored = null, disabled = false, locale, onIgnore, onUndo }: Props = $props();

  const captionId = $props.id();

  const DURATIONS: { value: IgnoreDuration; label: () => string }[] = [
    { value: '5min', label: m.airspace_ignore_five_minutes },
    { value: 'today', label: m.airspace_ignore_today },
    { value: 'always', label: m.airspace_ignore_always },
  ];

  /** The time for which the bar ignores taps, in milliseconds. */
  const TAP_LOCK_MS = 600;

  let lockedUntil = 0;
  const duration = $derived(ignored?.duration);

  const status = $derived.by(() => {
    if (!ignored) return null;
    if (ignored.duration === 'today') return m.airspace_ignored_today();
    if (ignored.duration === 'always') return m.airspace_ignored_always();
    let time = new Intl.DateTimeFormat(locale, { timeStyle: 'short' }).format(ignored.until);
    return m.airspace_ignored_until({ time });
  });

  function lock() {
    lockedUntil = performance.now() + TAP_LOCK_MS;
  }

  function tap({ timeStamp }: MouseEvent, action: () => void) {
    if (timeStamp < lockedUntil) return;
    lock();
    action();
  }

  $effect(() => {
    void duration;
    lock();
  });
</script>

<div class="ignore-bar">
  {#if status}
    <div class="row">
      <p class="status" role="status">{status}</p>
      <Button variant="secondary" {disabled} onclick={(event) => tap(event, () => onUndo?.())}>
        {m.airspace_ignore_undo()}
      </Button>
    </div>
  {:else}
    <div class="row" role="group" aria-labelledby={captionId}>
      <p class="caption" id={captionId}>{m.airspace_ignore_warnings()}</p>
      <div class={['segments', { disabled }]}>
        {#each DURATIONS as { value, label } (value)}
          <button type="button" {disabled} onclick={(event) => tap(event, () => onIgnore?.(value))}>
            {label()}
          </button>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .ignore-bar {
    container-type: inline-size;
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  p {
    margin: 0;
  }

  .caption {
    flex: 0 0 4.75rem;
    font: 600 0.9375rem / 1.2 var(--font-ui);
  }

  .status {
    flex: 1;
    min-width: 0;
    font: 600 1.0625rem / 1.2 var(--font-ui);
    font-variant-numeric: tabular-nums;
  }

  /* One control with the look of a secondary `Button`. */
  .segments {
    display: grid;
    flex: 1;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    overflow: hidden;
    border-radius: var(--radius-control);
  }

  button {
    height: var(--target-min);
    padding: 0;
    border: 0;
    background: var(--color-action-secondary-surface);
    color: var(--color-action-secondary-text);
    font: var(--text-button);
    white-space: nowrap;
    cursor: pointer;
    transition: background-color var(--duration-fast) var(--ease-standard);
  }

  button + button {
    border-inline-start: 2px solid light-dark(var(--color-slate-400), var(--color-slate-500));
  }

  button:active {
    background: var(--color-action-secondary-surface-pressed);
  }

  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .segments.disabled {
    opacity: 0.45;
  }

  /* A disabled button gets no mouse events, so a drag on it would not resize the sheet. */
  button:disabled {
    pointer-events: none;
  }

  /* The caption and the segments do not fit side by side in a narrow landscape panel. */
  @container (max-width: 300px) {
    .row:has(.segments) {
      flex-direction: column;
      align-items: stretch;
      gap: var(--space-1);
    }

    .caption {
      flex-basis: auto;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    button {
      transition: none;
    }
  }
</style>
