<!--
@component
The values of a task with their names, in up to three columns.
-->

<script lang="ts">
  import type { NamedValue } from './named-values.js';

  type Props = {
    /** The values. Each one has another name. */
    values: NamedValue[];
  };

  let { values }: Props = $props();
</script>

<dl>
  {#each values as { name, text, unit, stale, lines = [] } (name)}
    <div>
      <dt>{name}</dt>
      <dd class={{ stale }}>
        {text}
        {#if unit}<small>{unit}</small>{/if}
      </dd>
      {#each lines as { text, caution } (text)}
        <dd class={['line', { caution }]}>{text}</dd>
      {/each}
    </div>
  {/each}
</dl>

<style>
  /*
   * Three columns. They are smaller than a third, so that two times and a distance fit in a row of the side
   * panel on a small phone. A value that does not fit, for example with large text, starts a new row.
   */
  dl {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3) var(--space-2);
    margin: 0;
  }

  dl > div {
    flex: 0 0 28%;
    min-width: max-content;
  }

  dt {
    color: var(--color-text-muted);
    font: 600 0.9375rem / 1.2 var(--font-ui);
  }

  dd {
    margin: 0;
  }

  dt + dd {
    font: 700 1.625rem / 1.15 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  small {
    color: var(--color-text-muted);
    font: 600 0.9375rem / 1 var(--font-numeric);
  }

  .stale,
  .stale small {
    color: var(--color-value-stale);
  }

  .line {
    color: var(--color-text-muted);
    font: 600 1.0625rem / 1.3 var(--font-ui);
  }

  .caution {
    color: var(--color-caution-text);
  }
</style>
