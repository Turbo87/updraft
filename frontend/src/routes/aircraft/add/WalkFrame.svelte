<script lang="ts">
  import type { Snippet } from 'svelte';

  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    title: string;
    /** The part of the title that stays on one line. */
    registration?: string;
    hint?: string;
    /** The position of the question, counted from 0. */
    index: number;
    /** The number of questions. */
    count: number;
    onBack: () => void;
    children: Snippet;
  };

  let { title, registration = '', hint, index, count, onBack, children }: Props = $props();

  let titleParts = $derived(registration ? title.split(registration) : [title]);
</script>

<!-- One question on each page. On a phone in landscape, the question is beside the answers. -->
<div class="frame">
  <header>
    <button type="button" aria-label={m.back()} onclick={onBack}>
      <span aria-hidden="true" class="i-mdi-arrow-left"></span>
    </button>
    <span class="sr-only">{m.add_aircraft_step({ step: index + 1, count })}</span>
    <div class="bars" aria-hidden="true">
      {#each { length: count }, step (step)}
        <span class={{ past: step < index, current: step === index }}></span>
      {/each}
    </div>
  </header>
  <!-- The scrolling region must be keyboard-focusable. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <main tabindex="0">
    <div class="content">
      <div class="question">
        <h1>
          {#each titleParts as part, index (index)}
            {#if index > 0}<span class="registration">{registration}</span>{/if}{part}
          {/each}
        </h1>
        {#if hint}<p>{hint}</p>{/if}
      </div>
      <div class="answers">{@render children()}</div>
    </div>
  </main>
</div>

<style>
  .frame {
    --edge-start: calc(var(--space-5) + var(--safe-area-left));
    --edge-end: calc(var(--space-5) + var(--safe-area-right));
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    width: 100%;
    height: 100%;
    min-height: 0;
    background: var(--color-screen-surface-sunken);
    color: var(--color-text);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-block-start: var(--safe-area-top);
    padding-inline: calc(var(--space-2) + var(--safe-area-left)) var(--edge-end);
  }

  button {
    display: inline-flex;
    flex: 0 0 auto;
    align-items: center;
    justify-content: center;
    width: var(--target-flight);
    height: var(--target-flight);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font-size: 1.75rem;
    cursor: pointer;
  }

  button:active {
    background: var(--color-control-surface-pressed);
  }

  .bars {
    display: flex;
    flex: 1;
    gap: 0.25rem;
  }

  .bars span {
    flex: 1;
    height: 0.375rem;
    border-radius: 1rem;
    background: light-dark(var(--color-slate-300), var(--color-slate-700));
  }

  .bars .past {
    background: light-dark(var(--color-blue-400), var(--color-blue-700));
  }

  .bars .current {
    background: var(--color-action-primary-surface);
  }

  main {
    min-height: 0;
    overflow: hidden auto;
    outline-offset: -2px;
    overscroll-behavior-y: contain;
  }

  .content {
    --content-inset-start: var(--edge-start);
    --content-inset-end: var(--edge-end);
    box-sizing: border-box;
    width: min(100%, 36rem);
    margin-inline: auto;
    padding-block: var(--space-4) calc(var(--space-6) + var(--safe-area-bottom));
    padding-inline: var(--edge-start) var(--edge-end);
  }

  .question {
    margin-block-end: var(--space-6);
  }

  h1 {
    margin: 0;
    font: 700 2rem / 1.15 var(--font-ui);
    letter-spacing: -0.015em;
    overflow-wrap: anywhere;
    text-wrap: balance;
  }

  p {
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
    font: 500 1.125rem / 1.35 var(--font-ui);
    overflow-wrap: anywhere;
  }

  .registration {
    white-space: nowrap;
  }

  .answers {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
  }

  @media (max-height: 40rem) {
    h1 {
      font-size: 1.625rem;
    }

    .question {
      margin-block-end: var(--space-4);
    }
  }

  /* An open keyboard can make a window in portrait wider than high, so the width also matters. */
  @media (orientation: landscape) and (min-width: 36rem) and (max-height: 31rem) {
    .content {
      --content-inset-start: 0px;
      --content-inset-end: 0px;
      display: grid;
      grid-template-columns: 2fr 3fr;
      gap: var(--space-6);
      width: min(100%, 52rem);
      padding-block-start: 0;
    }

    .question {
      position: sticky;
      top: 0;
      align-self: start;
    }
  }
</style>
