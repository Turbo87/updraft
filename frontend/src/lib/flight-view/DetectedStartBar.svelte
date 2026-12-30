<!--
@component
Asks the pilot on the map whether the last start begins the task.

The bar ignores taps for 600 ms after it opens, after each tap, and after each new start. A tap for the
earlier start then does not accept the new one, and a second tap in turbulence has no effect. The time of
the tap counts, also when a slow phone handles the tap later. A new problem of the same start does not block taps.
-->

<script lang="ts">
  import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';

  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { TapLock } from '#lib/tap-lock.js';
  import { taskTimeText } from '#lib/task/progress.js';
  import QuestionBar from './QuestionBar.svelte';

  type Props = {
    start: TaskTime;
    /** The texts of the problems of this start, see `startProblemTexts()`. */
    problems?: string[];
    /** The last start can change, so a tap must have no effect. */
    disabled?: boolean;
    /** Rejects if the start did not change. */
    onAccept: () => Promise<unknown>;
    /** Hides the bar until the next start. Rejects if this failed. */
    onIgnore: () => Promise<unknown>;
  };

  let { start, problems = [], disabled = false, onAccept, onIgnore }: Props = $props();

  const tapLock = new TapLock();
  let failed = $state(false);

  const milliseconds = $derived(start.unixMilliseconds);
  const time = $derived(taskTimeText(start));

  async function tap(event: MouseEvent, action: () => Promise<unknown>) {
    if (tapLock.ignores(event)) return;
    tapLock.lock();
    failed = false;
    try {
      await action();
    } catch {
      failed = true;
    }
  }

  $effect(() => {
    void milliseconds;
    tapLock.lock();
    failed = false;
  });
</script>

<QuestionBar label={m.task_start_detected()}>
  {#snippet text()}{m.task_start_detected()} <strong>{time}</strong>{/snippet}
  {#snippet details()}
    <span class="problems">
      {#each problems as problem, index (problem)}
        {index > 0 ? ' · ' : ''}<span>{problem}</span>
      {/each}
    </span>
  {/snippet}
  {#snippet actions()}
    <Button size="large" variant="secondary" {disabled} onclick={(event) => tap(event, onIgnore)}>
      {m.task_start_ignore()}
    </Button>
    <Button size="large" {disabled} onclick={(event) => tap(event, onAccept)}>
      {m.task_start_accept()}
    </Button>
  {/snippet}
  {#if failed}<p class="error" role="alert">{m.task_failed()}</p>{/if}
</QuestionBar>

<style>
  strong {
    font: 700 min(1.625rem, 32px, 12cqi) / 1.1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .problems {
    color: var(--color-caution-text);
  }

  .problems span {
    display: inline-block;
  }

  .error {
    flex-basis: 100%;
    margin: 0;
    color: var(--color-error-text);
    font: var(--text-caption);
  }
</style>
