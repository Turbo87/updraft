<!--
@component
The sheet that shows the QNH in its header, with a row of buttons that change it
by 1 hPa and by 5 hPa. A larger sign on a button means a larger step.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';

  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { SelectedValue } from '#lib/selected-value.svelte.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import StepButtons from '#lib/StepButtons.svelte';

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

  const selected = new SelectedValue(
    () => qnh,
    (value) => setQnh(value),
  );

  function label(step: number): string {
    return step > 0 ? m.qnh_increase({ step }) : m.qnh_decrease({ step: -step });
  }
</script>

<MapSheet --panel-width="16rem" label="QNH" {onCoveredArea}>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader {compact} {onClose}>
      <div class="reading">
        <h2>QNH</h2>
        <p aria-live="polite"><strong>{selected.shown}</strong> <span>hPa</span></p>
      </div>
    </SheetHeader>
  {/snippet}
  <div class="content">
    <StepButtons
      steps={[-5, -1, 1, 5]}
      {label}
      atMin={selected.shown <= MIN}
      atMax={selected.shown >= MAX}
      onStep={(step) => void selected.select(Math.min(MAX, Math.max(MIN, selected.shown + step)))}
    />
    {#if selected.failed}<p class="error" role="alert">{m.qnh_save_failed()}</p>{/if}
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
  }
</style>
