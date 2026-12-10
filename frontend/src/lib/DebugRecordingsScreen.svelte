<script lang="ts">
  import type { DebugRecordingFile, DebugRecordingStatus } from './client/index.js';

  import { resolve } from '$app/paths';

  import Card from './Card.svelte';
  import { formatDataSize } from './data-size.js';
  import DebugRecordingSheet from './DebugRecordingSheet.svelte';
  import { m } from './paraglide/messages.js';
  import ScreenScaffold from './ScreenScaffold.svelte';

  type DebugRecordingsScreenProps = {
    enabled: boolean;
    status: DebugRecordingStatus;
    /** The recordings, newest first, or `undefined` while they load. */
    recordings: readonly DebugRecordingFile[] | undefined;
    listFailed: boolean;
    /** Android shares a file. Desktop shows it in the file manager. */
    shareAction: 'share' | 'showInFolder';
    locale: string;
    onEnabledChange: (enabled: boolean) => Promise<void>;
    onShare: (name: string) => Promise<void>;
    onDelete: (name: string) => Promise<void>;
  };

  let {
    enabled,
    status,
    recordings,
    listFailed,
    shareAction,
    locale,
    onEnabledChange,
    onShare,
    onDelete,
  }: DebugRecordingsScreenProps = $props();

  let switchPending = $state(false);
  let switchFailed = $state(false);
  let selectedName = $state<string | null>(null);
  let sheet = $state<{ handleBack(): boolean }>();

  let selected = $derived(recordings?.find((recording) => recording.name === selectedName) ?? null);
  let startFormat = $derived(
    new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }),
  );

  /** Closes the topmost overlay. Returns `false` when nothing was open. */
  export function handleBack(): boolean {
    return sheet?.handleBack() ?? false;
  }

  async function changeEnabled(next: boolean): Promise<void> {
    switchFailed = false;
    switchPending = true;
    try {
      await onEnabledChange(next);
    } catch {
      switchFailed = true;
    } finally {
      switchPending = false;
    }
  }

  function requestEnabledChange(event: Event & { currentTarget: HTMLInputElement }): void {
    let next = event.currentTarget.checked;
    event.currentTarget.checked = enabled;
    void changeEnabled(next);
  }
</script>

<ScreenScaffold
  backHref={resolve('/menu')}
  backLabel={m.back_to_main_menu()}
  title={m.debug_recordings_heading()}
>
  <div class="layout">
    <Card>
      <label class={['switch-row', { pending: switchPending }]}>
        <span class="switch-label">
          {m.debug_recording_switch()}
          {#if switchPending}
            <span class="switch-status">
              <span aria-hidden="true" class="i-mdi-loading spinner"></span>
              {enabled ? m.debug_recording_stopping() : m.debug_recording_starting()}
            </span>
          {/if}
        </span>
        <span class="checkbox-control">
          <input
            type="checkbox"
            role="switch"
            checked={enabled}
            disabled={switchPending}
            onchange={requestEnabledChange}
          />
          <span aria-hidden="true" class="checkbox-visual">
            <span class="i-mdi-check-bold"></span>
          </span>
        </span>
      </label>
      {#if switchFailed}
        <div class="error" role="alert">
          <span aria-hidden="true" class="i-mdi-alert-circle-outline"></span>
          <p>{m.debug_recording_switch_error()}</p>
        </div>
      {:else if status.lastError}
        <div class="error" role="alert">
          <span aria-hidden="true" class="i-mdi-alert-circle-outline"></span>
          <p>{m.debug_recording_failed({ error: status.lastError })}</p>
        </div>
      {/if}
      <p class="privacy">
        <span aria-hidden="true" class="i-mdi-shield-account-outline"></span>
        <span>{m.debug_recording_privacy()}</span>
      </p>
    </Card>

    {#if recordings === undefined}
      <p class={['list-state', { failed: listFailed }]}>
        {#if listFailed}
          {m.debug_recordings_load_error()}
        {:else}
          <span aria-hidden="true" class="i-mdi-loading spinner"></span>
          {m.debug_recordings_loading()}
        {/if}
      </p>
    {:else if recordings.length === 0}
      <div class="empty-state">
        <span aria-hidden="true" class="i-mdi-file-document-multiple-outline empty-icon"></span>
        <h2>{m.debug_recordings_empty_title()}</h2>
        <p>{m.debug_recordings_empty_description()}</p>
      </div>
    {:else}
      <section aria-labelledby="debug-recordings-files">
        <h2 class="section-heading" id="debug-recordings-files">{m.debug_recordings_files()}</h2>
        <Card>
          <ul class="files">
            {#each recordings as recording (recording.name)}
              <li>
                <button
                  class="file-row"
                  aria-haspopup="dialog"
                  type="button"
                  onclick={() => (selectedName = recording.name)}
                >
                  <span class="file-main">
                    <span class="file-start">{startFormat.format(recording.startedAt)}</span>
                    {#if recording.name === status.activeFile}
                      <span class="recording-badge">
                        <span aria-hidden="true" class="i-mdi-record-circle"></span>
                        {m.debug_recording_active()}
                      </span>
                    {:else}
                      <span class="file-size">{formatDataSize(recording.size)}</span>
                    {/if}
                  </span>
                  <span aria-hidden="true" class="i-mdi-chevron-right chevron"></span>
                </button>
              </li>
            {/each}
          </ul>
        </Card>
      </section>
    {/if}
  </div>
</ScreenScaffold>

<DebugRecordingSheet
  bind:this={sheet}
  recording={selected}
  active={selected !== null && selected.name === status.activeFile}
  title={selected ? startFormat.format(selected.startedAt) : ''}
  size={selected ? formatDataSize(selected.size) : ''}
  {shareAction}
  onClose={() => (selectedName = null)}
  onStop={() => changeEnabled(false)}
  {onShare}
  {onDelete}
/>

<style>
  .layout {
    display: grid;
    gap: var(--space-6);
  }

  h2,
  p {
    margin: 0;
  }

  .switch-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: var(--target-min);
    padding: var(--space-2) var(--space-5);
    color: var(--color-text);
    font: var(--text-row-label);
    cursor: pointer;
  }

  .switch-row.pending {
    cursor: wait;
  }

  .switch-label {
    display: grid;
    gap: var(--space-1);
  }

  .switch-status {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  .spinner {
    animation: debug-recordings-spin 900ms linear infinite;
  }

  .checkbox-control {
    position: relative;
    display: inline-flex;
    flex: 0 0 auto;
    width: 1.5rem;
    height: 1.5rem;
  }

  .checkbox-control input {
    position: absolute;
    z-index: 1;
    inset: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }

  .checkbox-visual {
    display: inline-flex;
    width: 100%;
    height: 100%;
    align-items: center;
    justify-content: center;
    border: 2px solid var(--color-border-strong);
    border-radius: 0.1875rem;
    background: var(--color-card-surface);
    color: var(--color-white);
    pointer-events: none;
  }

  .checkbox-visual > span {
    font-size: 1.25rem;
    line-height: 1;
    opacity: 0;
  }

  .checkbox-control input:checked + .checkbox-visual {
    border-color: var(--color-action-primary-surface);
    background: var(--color-action-primary-surface);
  }

  .checkbox-control input:checked + .checkbox-visual > span {
    opacity: 1;
  }

  .checkbox-control input:focus-visible + .checkbox-visual {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  .checkbox-control input:disabled {
    cursor: wait;
  }

  .checkbox-control input:disabled + .checkbox-visual {
    opacity: 0.55;
  }

  .error,
  .privacy {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-5);
    border-block-start: 1px solid var(--color-separator);
    font: var(--text-caption);
  }

  .error > :first-child,
  .privacy > :first-child {
    flex: 0 0 auto;
    margin-block-start: 0.0625rem;
    font-size: 1.25rem;
    line-height: 1;
  }

  .error {
    color: var(--color-error-text);
    font-weight: 500;
  }

  .privacy {
    color: var(--color-text-muted);
  }

  .section-heading {
    margin: 0 0 var(--space-2);
    padding-inline: var(--space-1);
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .files {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .files li + li {
    border-block-start: 1px solid var(--color-separator);
  }

  .file-row {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: var(--target-min);
    padding: var(--space-2) var(--space-3) var(--space-2) var(--space-5);
    border: 0;
    background: transparent;
    color: var(--color-text);
    font: var(--text-row-detail);
    text-align: start;
    cursor: pointer;
    transition: background-color var(--duration-fast) var(--ease-standard);
  }

  .file-row:active {
    background: var(--color-control-surface-pressed);
  }

  .file-row:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .file-main {
    display: flex;
    flex: 1 1 auto;
    flex-wrap: wrap;
    align-items: center;
    gap: 0 var(--space-3);
    min-width: 0;
  }

  .file-start {
    flex: 1 0 auto;
    max-width: 100%;
    font-variant-numeric: tabular-nums;
  }

  .file-size,
  .recording-badge {
    flex: 0 0 auto;
    margin-inline-start: auto;
    white-space: nowrap;
  }

  .file-size {
    color: var(--color-value-text);
    font: var(--text-row-value);
    font-variant-numeric: tabular-nums;
  }

  .recording-badge {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--color-error-text);
    font: var(--text-caption);
    font-weight: 600;
  }

  .recording-badge > span {
    font-size: 1.125rem;
    animation: debug-recordings-pulse 2s ease-in-out infinite;
  }

  .chevron {
    flex: 0 0 auto;
    color: var(--color-text-muted);
    font-size: 1.5rem;
    line-height: 1;
  }

  .list-state {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-inline: var(--space-1);
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .list-state.failed {
    color: var(--color-error-text);
  }

  .empty-state {
    display: flex;
    min-height: 16rem;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-3);
    padding: var(--space-6) var(--space-5);
    color: var(--color-text);
    text-align: center;
  }

  .empty-icon {
    color: var(--color-text-muted);
    font-size: 3rem;
    line-height: 1;
  }

  .empty-state h2 {
    font: 700 1.375rem / 1.25 var(--font-ui);
  }

  .empty-state p {
    max-width: 18rem;
    color: var(--color-text-muted);
    font: var(--text-body);
  }

  @keyframes debug-recordings-spin {
    to {
      transform: rotate(1turn);
    }
  }

  @keyframes debug-recordings-pulse {
    50% {
      opacity: 0.35;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .file-row {
      transition: none;
    }

    .spinner,
    .recording-badge > span {
      animation: none;
    }
  }
</style>
