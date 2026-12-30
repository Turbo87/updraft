<!--
@component
Opens the microphone controls on the map. Only Stop audio changes the saved mode.
-->
<script lang="ts">
  import type { AudioStatus } from '#lib/client/index.js';

  import { resolve } from '$app/paths';

  import { audioError } from '#lib/audio-status.js';
  import Button from '#lib/Button.svelte';
  import { formatRecordingSize } from '#lib/data-size.js';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    status: AudioStatus;
    open?: boolean;
    onStop: () => Promise<void>;
  };

  let { status, open = $bindable(false), onStop }: Props = $props();
  let pending = $state(false);
  let failed = $state(false);
  let stopped = $state(false);
  const error = $derived(audioError(status.state));
  const seconds = $derived(Math.floor(status.frames / 48_000));
  const elapsed = $derived(`${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`);

  function close() {
    open = false;
  }

  $effect(() => {
    if (open && status.state !== 'recording') close();
  });

  $effect(() => {
    if (!stopped) return;
    let timer = setTimeout(() => (stopped = false), 3000);
    return () => clearTimeout(timer);
  });

  async function stop() {
    pending = true;
    failed = false;
    try {
      await onStop();
      stopped = true;
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }
</script>

{#if error}
  <a class="indicator warning" href={resolve('/(developer)/debug-recordings')}>
    <span class="i-mdi-microphone-off" aria-hidden="true"></span>
    {error}
    <span class="i-mdi-chevron-right" aria-hidden="true"></span>
  </a>
{:else if status.state === 'recording'}
  {#if open}
    <section aria-label={m.audio_active()}>
      <div class="title">
        <span class="i-mdi-record-circle" aria-hidden="true"></span>
        {status.low ? m.audio_low() : m.audio_active()}
      </div>
      <div class="stats">
        <strong>{elapsed}</strong>
        <strong>{formatRecordingSize(status.bytes)}</strong>
      </div>
      {#if failed}
        <p role="alert">{m.audio_stop_error()}</p>
      {:else}
        <p>{status.low ? m.audio_low_detail() : m.audio_continues()}</p>
        {#if status.mode === 'auto'}<p>{m.audio_stop_ends_auto()}</p>{/if}
      {/if}
      <div class="actions">
        <Button size="large" variant="secondary" onclick={close}>{m.close()}</Button>
        <Button size="large" loading={pending} onclick={stop}>
          {#if !pending}<span aria-hidden="true" class="i-mdi-stop"></span>{/if}
          {m.audio_stop()}
        </Button>
      </div>
    </section>
  {:else}
    <button
      type="button"
      class={['indicator', { warning: status.low }]}
      aria-label={status.low ? `${m.audio_active()}, ${m.audio_low()}` : m.audio_active()}
      onclick={() => (open = true)}
    >
      <span class="i-mdi-microphone" aria-hidden="true"></span>
      <span class="dot" aria-hidden="true"></span>
      {#if status.low}{m.audio_low()}{/if}
    </button>
  {/if}
{:else if failed}
  <a class="indicator warning" href={resolve('/(developer)/debug-recordings')}>
    {m.audio_change_error()}
  </a>
{:else if stopped}
  <p role="status">{m.audio_stopped()} {m.audio_continues()}</p>
{/if}

<style>
  section,
  .indicator,
  [role='status'] {
    align-self: flex-start;
    color: var(--color-map-overlay-text);
    background: var(--color-map-overlay-surface);
    box-shadow: var(--shadow-overlay);
    font: var(--text-row-label);
    border-radius: var(--radius-card);
  }

  .indicator,
  .title,
  .actions,
  .stats {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .indicator {
    position: relative;
    min-width: var(--target-flight);
    min-height: var(--target-flight);
    justify-content: center;
    border-radius: 2rem;
    cursor: pointer;
    border: 0;
    padding: 0;
    touch-action: manipulation;
    text-decoration: none;
  }

  .indicator:active {
    filter: brightness(0.85);
  }

  .indicator:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  .indicator span {
    flex-shrink: 0;
    font-size: 1.75rem;
  }

  .dot {
    position: absolute;
    top: 0.125rem;
    right: 0.125rem;
    background: var(--color-error-text);
    width: 1rem;
    height: 1rem;
    border-radius: 50%;
    border: 2px solid var(--color-map-overlay-surface);
  }

  .warning {
    background: var(--color-warning-surface);
    color: var(--color-warning-text);
    padding: var(--space-2) var(--space-3);
  }

  section,
  [role='status'] {
    width: 100%;
    max-width: 22rem;
    padding: var(--space-3);
    display: grid;
    gap: var(--space-2);
  }

  .title span,
  [role='alert'] {
    color: var(--color-error-text);
  }

  .stats {
    font: var(--text-value-md);
    font-variant-numeric: tabular-nums;
    gap: var(--space-4);
    flex-wrap: wrap;
  }

  .stats strong + strong {
    padding-left: var(--space-4);
    border-left: 1px solid var(--color-separator);
  }

  p {
    font: var(--text-row-detail);
    margin: 0;
  }

  .actions {
    flex-wrap: wrap;
  }

  .actions :global(button) {
    flex: 1 0 auto;
    padding-inline: var(--space-2);
  }

  .actions :global(button:last-child) {
    flex-grow: 1.7;
  }
</style>
