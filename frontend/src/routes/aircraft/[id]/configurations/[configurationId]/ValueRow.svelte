<script lang="ts">
  type Props = {
    label: string;
    detail?: string;
    value: string;
    onclick: () => void;
  };

  let { label, detail, value, onclick }: Props = $props();
</script>

<!-- A row of a list that opens a dialog to change the value. -->
<button type="button" class="value-row" aria-haspopup="dialog" {onclick}>
  <span class="values">
    <span class="text">
      <span class="label">{label}</span>
      {#if detail}<span class="detail">{detail}</span>{/if}
    </span>
    <span class="value">{value}</span>
  </span>
  <span aria-hidden="true" class="i-mdi-chevron-right chevron"></span>
</button>

<style>
  .value-row {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-4);
    width: 100%;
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

  /* With large text, the value moves below the label. */
  .values {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    align-items: center;
    column-gap: var(--space-4);
    min-width: 0;
  }

  .text {
    display: grid;
    flex: 1 1 7rem;
    min-width: 0;
  }

  .label {
    overflow-wrap: anywhere;
    font: var(--text-row-label);
  }

  .detail {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .value {
    color: var(--color-value-text);
    font: var(--text-row-value);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .chevron {
    flex: 0 0 auto;
    color: var(--color-text-muted);
    font-size: 1.75rem;
    line-height: 1;
  }
</style>
