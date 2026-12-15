<script lang="ts">
  import type { Snippet } from 'svelte';

  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /** Shows in a column before the label. */
    mark?: Snippet;
    label: string;
    detail?: string;
    /** Says why the value is probably wrong. */
    warning?: string;
    /** Renders the texts with a format, for example with subscripts. */
    formatText?: Snippet<[string]>;
    value: string;
    /**
     * Whether the pilot entered the value. `false` shows the value with less contrast. Without this
     * property, the row does not make this difference.
     */
    own?: boolean;
    onclick: () => void;
  };

  let { mark, label, detail, warning, formatText = plain, value, own, onclick }: Props = $props();
</script>

{#snippet plain(text: string)}{text}{/snippet}

<!-- A row of a list that opens a dialog to change the value. -->
<button type="button" class="value-row" aria-haspopup="dialog" {onclick}>
  {#if mark}<span class="mark">{@render mark()}</span>{/if}
  <span class="values">
    <span class="text">
      <span class="label">{@render formatText(label)}</span>
      {#if detail}<span class="detail">{@render formatText(detail)}</span>{/if}
      {#if warning}<span class="warning">{@render formatText(warning)}</span>{/if}
    </span>
    <span class={['value', { muted: own === false }]}>
      {#if own}<span class="sr-only">{m.speed_own()}</span>{/if}
      {value}
    </span>
  </span>
  <span aria-hidden="true" class="i-mdi-chevron-right chevron"></span>
</button>

<style>
  .value-row {
    box-sizing: border-box;
    display: flex;
    width: 100%;
    align-items: center;
    gap: var(--space-1);
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-5);
    border: 0;
    background: none;
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
  }

  :global(.value-row) + .value-row {
    border-block-start: 1px solid var(--color-separator);
  }

  .value-row:active {
    background: var(--color-control-surface-pressed);
  }

  .value-row:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  /* The value moves below the label when the longest word of the label has no space beside it. */
  .values {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    align-items: center;
    column-gap: var(--space-2);
    min-width: 0;
  }

  .mark {
    flex: 0 0 auto;
    margin-inline: calc(-1 * var(--space-1)) var(--space-2);
  }

  .text {
    flex: 1 1 min-content;
    min-width: 0;
  }

  .text > span {
    display: block;
  }

  .label {
    overflow-wrap: break-word;
    font: var(--text-row-label);
  }

  .detail {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .warning {
    color: var(--color-caution-text);
    font: var(--text-row-detail);
    font-weight: 600;
  }

  .value {
    color: var(--color-value-text);
    font: var(--text-row-value);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .value.muted {
    color: var(--color-text-muted);
  }

  .chevron {
    flex: 0 0 auto;

    color: var(--color-text-muted);
    font-size: 1.75rem;
    line-height: 1;
  }
</style>
