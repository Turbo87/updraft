<!--
@component
The sheet that shows the QNH in its header, with a row of buttons that change it
by 1 hPa and by 5 hPa. A larger sign on a button means a larger step.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';

  import { untrack } from 'svelte';

  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';

  type Props = {
    /** The current QNH in hPa. */
    qnh: number;
    /** Sets the QNH in hPa. Rejects if the change failed. */
    setQnh: (qnh: number) => Promise<void>;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    /** Runs after the close button. */
    onClose: () => void;
  };

  let { qnh, setQnh, onCoveredArea, onClose }: Props = $props();

  /** The limits of the QNH in the core, in hPa. */
  const MIN = 850;
  const MAX = 1100;

  /**
   * The QNH that the pilot selected, until the core publishes it.
   *
   * Each tap counts from this value, because `qnh` can still have the value
   * from before the last tap.
   */
  let selected = $state<number | null>(null);
  let saving = false;
  let failed = $state(false);
  const shown = $derived(selected ?? qnh);

  // While a change is pending, the published value can be older than the selected one.
  $effect(() => {
    void qnh;
    untrack(() => {
      if (!saving) selected = null;
    });
  });

  async function change(step: number) {
    selected = Math.min(MAX, Math.max(MIN, shown + step));
    failed = false;
    if (saving) return;
    saving = true;
    try {
      // One command at a time, so that the last tap decides the final value.
      let sent: number | null = null;
      while (selected !== sent) {
        sent = selected;
        await setQnh(sent);
      }
    } catch {
      failed = true;
      selected = null;
    } finally {
      saving = false;
    }
  }
</script>

{#snippet button(step: number)}
  {@const hectopascals = Math.abs(step)}
  <button
    type="button"
    aria-label={step > 0
      ? m.qnh_increase({ step: hectopascals })
      : m.qnh_decrease({ step: hectopascals })}
    disabled={step > 0 ? shown >= MAX : shown <= MIN}
    onclick={() => change(step)}
  >
    <span
      aria-hidden="true"
      class={[step > 0 ? 'i-mdi-plus-thick' : 'i-mdi-minus-thick', { large: hectopascals > 1 }]}
    ></span>
  </button>
{/snippet}

<MapSheet --panel-width="16rem" label="QNH" {onCoveredArea}>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader {compact} {onClose}>
      <div class="reading">
        <h2>QNH</h2>
        <p aria-live="polite"><strong>{shown}</strong> <span>hPa</span></p>
      </div>
    </SheetHeader>
  {/snippet}
  <div class="content">
    <div class="steps">
      {@render button(-5)}{@render button(-1)}{@render button(1)}{@render button(5)}
    </div>
    {#if failed}<p class="error" role="alert">{m.qnh_save_failed()}</p>{/if}
  </div>
</MapSheet>

<style>
  /* With large text, the value wraps below the name. */
  .reading {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    align-items: baseline;
    column-gap: var(--space-2);
    min-width: 0;
  }

  h2 {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-row-label);
  }

  .reading p {
    margin: 0;
    white-space: nowrap;
  }

  strong {
    font: 700 2.5rem / 1.1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  .reading span {
    color: var(--color-text-muted);
    font: 600 1.25rem / 1 var(--font-numeric);
  }

  .content {
    padding: 0 var(--space-4) var(--space-4);
  }

  .steps {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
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

  .error {
    margin: var(--space-3) 0 0;
    color: var(--color-error-text);
    font: var(--text-caption);
  }

  /* The layout of a phone in landscape has little height. */
  @media (orientation: landscape) and (max-height: 36rem) {
    .content {
      padding-bottom: var(--space-3);
    }

    button {
      height: 3.5rem;
    }
  }
</style>
