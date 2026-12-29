<!--
@component
A result row that opens the details of an engine run. It shows the start and the duration of the run.
-->

<script lang="ts">
  import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun.js';

  import { resolve } from '$app/paths';

  import { m } from '#lib/paraglide/messages.js';
  import { formatRunDuration, formatRunTime } from '../../../engine-runs/[id]/engine-run-format';

  type Props = {
    run: TrailEngineRun;
    /** The UTC up to which a running engine counts, in Unix milliseconds. */
    now: number;
  };

  let { run, now }: Props = $props();

  const id = $derived(String(run.start));
</script>

<a href={resolve('/(map-inspector)/engine-runs/[id]', { id })}>
  <span aria-hidden="true" class="i-mdi-engine lead"></span>
  <span class="text">
    <span class="name">{m.engine_run_label()}</span>
    <span class="detail">{formatRunTime(run.start, 'short')} · {formatRunDuration(run, now)}</span>
  </span>
</a>

<style>
  a {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-4);
    color: var(--color-text);
    text-decoration: none;
  }

  a:active {
    background: var(--color-control-surface-pressed);
  }

  a:focus-visible {
    outline-offset: -2px;
  }

  .lead {
    flex: 0 0 2rem;
    font-size: 1.75rem;
  }

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .name {
    font: var(--text-row-label);
  }

  .detail {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    font-variant-numeric: tabular-nums;
  }
</style>
