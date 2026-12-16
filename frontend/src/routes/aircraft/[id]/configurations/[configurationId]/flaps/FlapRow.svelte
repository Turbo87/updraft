<script lang="ts">
  import type { FlapSetting } from '#lib/protocol/generated/FlapSetting.js';
  import type { SpeedUnit } from '#lib/units.js';
  import type { SpeedAxis } from './FlapBar.svelte';

  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayQuantity, speedQuantity } from '#lib/quantity.js';
  import SpeedSymbols from '#lib/SpeedSymbols.svelte';
  import { bestUpTo, flapWarning } from './flap-settings.js';
  import FlapBar from './FlapBar.svelte';

  type Props = {
    settings: FlapSetting[];
    index: number;
    axis: SpeedAxis;
    vne: number | null;
    unit: SpeedUnit;
    onclick: () => void;
  };

  let { settings, index, axis, vne, unit, onclick }: Props = $props();

  let setting = $derived(settings[index]!);
  let quantity = $derived(speedQuantity(unit));
  let warning = $derived(flapWarning(settings, index, vne));
  let best = $derived.by(() => {
    let { bestFromMetersPerSecond: from, maxMetersPerSecond: max } = setting;
    if (from === null) return undefined;
    let upTo = bestUpTo(settings, index);
    let to = Math.min(upTo ?? from, max ?? Infinity);
    return to > from
      ? m.flap_best_range({ from: speedText(from), to: speedText(to) })
      : m.flap_best_from({ speed: speedText(from) });
  });

  function speedText(speed: number): string {
    return formatDisplayQuantity(speed, quantity);
  }
</script>

<!-- A flap setting with its speeds. The row opens a dialog to change them. The list shows the unit. -->
<button type="button" class="flap-row" aria-haspopup="dialog" {onclick}>
  <span class="name">{setting.name}</span>
  <span class="content">
    <span class="speeds">
      {#if best}<span><span class="sr-only">{m.flap_best()}</span> {best}</span>{/if}
      {#if setting.maxMetersPerSecond !== null}
        <span class="max">{m.flap_max({ speed: speedText(setting.maxMetersPerSecond) })}</span>
      {/if}
      {#if best || setting.maxMetersPerSecond !== null}
        <span class="sr-only">{unit}</span>
      {/if}
      {#if !best && setting.maxMetersPerSecond === null}
        <span class="missing">{m.speed_missing()}</span>
      {/if}
    </span>
    <FlapBar {settings} {index} {axis} {vne} />
  </span>
  <span aria-hidden="true" class="i-mdi-chevron-right chevron"></span>
  {#if warning}<span class="warning"><SpeedSymbols text={warning} /></span>{/if}
</button>

<style>
  .flap-row {
    box-sizing: border-box;
    display: flex;
    flex-wrap: wrap;
    width: 100%;
    align-items: center;
    gap: 0 var(--space-3);
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-5);
    border: 0;
    border-block-start: 1px solid var(--color-separator);
    background: none;
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
  }

  .flap-row:active {
    background: var(--color-control-surface-pressed);
  }

  .flap-row:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  /* The list sets the width, so that all bars have the same scale. */
  .name {
    flex: 0 0 auto;
    width: min(var(--flap-name-width), 25%);
    overflow-wrap: anywhere;
    font: var(--text-row-label);
  }

  .content {
    flex: 1;
    min-width: 0;
  }

  .speeds {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    column-gap: var(--space-2);
    font: var(--text-row-detail);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    white-space: nowrap;
  }

  .max {
    margin-inline-start: auto;
  }

  .max,
  .missing {
    color: var(--color-text-muted);
  }

  .warning {
    flex: 0 0 100%;
    color: var(--color-caution-text);
    font: var(--text-row-detail);
    font-weight: 600;
  }

  .chevron {
    flex: 0 0 auto;
    margin-inline-start: calc(-1 * var(--space-2));
    color: var(--color-text-muted);
    font-size: 1.75rem;
    line-height: 1;
  }
</style>
