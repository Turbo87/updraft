<!--
@component
Asks the pilot on the map whether a detected engine run is one, and offers the undo of its removal.

The background of "Yes" fills during the time for the answer, because the run counts as confirmed after it.
The bar does not close itself at the end of this time.

The bar ignores taps for 600 ms after it opens, after each tap, and after each new question or undo.
-->

<script lang="ts">
  import type { EngineRunPrompt } from '#lib/stores/engine-run-prompt.svelte.js';

  import Button from '#lib/Button.svelte';
  import { formatRunPeriod } from '#lib/engine-run-format.js';
  import { m } from '#lib/paraglide/messages.js';
  import { ANSWER_TIME } from '#lib/stores/engine-run-prompt.svelte.js';
  import { TapLock } from '#lib/tap-lock.js';
  import QuestionBar from './QuestionBar.svelte';

  type Props = {
    prompt: EngineRunPrompt;
    onConfirm: () => void;
    onRemove: () => void;
    /** Undoes the removal. */
    onUndo: () => void;
  };

  let { prompt, onConfirm, onRemove, onUndo }: Props = $props();

  const tapLock = new TapLock();

  const run = $derived(prompt.run);
  const since = $derived(prompt.since);
  /** The start of the fill in milliseconds from now. It is negative when a sheet covered the bar before. */
  const fillDelay = $derived(since - performance.now());

  function tap(event: MouseEvent, action: () => void) {
    if (tapLock.ignores(event)) return;
    tapLock.lock();
    action();
  }

  $effect(() => {
    void since;
    tapLock.lock();
  });
</script>

<QuestionBar label={m.engine_run_label()}>
  {#snippet text()}
    <span>
      <span aria-hidden="true" class="i-mdi-engine icon"></span>
      {#if prompt.removed}
        {m.engine_run_removed()}
      {:else if run.stop === null}
        {m.engine_run_running_question()}
      {:else}
        {m.engine_run_question()}
      {/if}
    </span>
    {#if !prompt.removed}<span class="period">{formatRunPeriod(run)}</span>{/if}
  {/snippet}
  {#snippet actions()}
    {#if prompt.removed}
      <Button size="large" variant="secondary" onclick={(event) => tap(event, onUndo)}>
        {m.engine_run_undo()}
      </Button>
    {:else}
      <Button size="large" variant="secondary" onclick={(event) => tap(event, onRemove)}>
        {m.engine_run_no()}
      </Button>
      <Button
        size="large"
        variant="secondary"
        style="position: relative; overflow: hidden"
        onclick={(event) => tap(event, onConfirm)}
      >
        {m.engine_run_yes()}
        {#key since}
          <span
            aria-hidden="true"
            class="fill"
            style:animation-delay="{fillDelay}ms"
            style:animation-duration="{ANSWER_TIME}ms"
          >
            {m.engine_run_yes()}
          </span>
        {/key}
      </Button>
    {/if}
  {/snippet}
</QuestionBar>

<style>
  .icon {
    display: inline-block;
    margin-inline-end: 4px;
    font-size: 1.25em;
    vertical-align: -0.2em;
  }

  .period {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  /* The fill has its own text above the text of the button, so each part of the text keeps its contrast. */
  .fill {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--color-action-primary-surface);
    color: var(--color-action-primary-text);
    animation: fill linear both;
  }

  @keyframes fill {
    from {
      clip-path: inset(0 100% 0 0);
    }
    to {
      clip-path: inset(0);
    }
  }
</style>
