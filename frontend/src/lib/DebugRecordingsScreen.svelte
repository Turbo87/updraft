<script lang="ts">
  import type { AudioMode, DebugRecordingFile, DebugRecordingStatus } from './client/index.js';

  import { resolve } from '$app/paths';

  import { audioError } from './audio-status.js';
  import Button from './Button.svelte';
  import Card from './Card.svelte';
  import Checkbox from './Checkbox.svelte';
  import { formatRecordingSize } from './data-size.js';
  import DebugRecordingSheet from './DebugRecordingSheet.svelte';
  import InlineChoiceGroup from './InlineChoiceGroup.svelte';
  import { m } from './paraglide/messages.js';
  import ScreenScaffold from './ScreenScaffold.svelte';

  type DebugRecordingsScreenProps = {
    enabled: boolean;
    status: DebugRecordingStatus;
    /** The recordings, newest first, or `undefined` while they load. */
    recordings: readonly DebugRecordingFile[] | undefined;
    listFailed: boolean;
    /** Android can share the entire group. Desktop reveals the debug file. */
    shareAction: 'share' | 'showInFolder';
    locale: string;
    /** Without this measurement, the audio mode `auto` records nothing. */
    engineNoiseMeasured: boolean;
    onAudioChange?: (mode: AudioMode) => Promise<void>;
    onEnabledChange: (enabled: boolean) => Promise<void>;
    onReplay: (name: string) => void;
    onShare: (name: string, includeAudio: boolean) => Promise<void>;
    onDelete: (name: string) => Promise<void>;
  };

  let {
    enabled,
    status,
    recordings,
    listFailed,
    shareAction,
    locale,
    engineNoiseMeasured,
    onAudioChange,
    onEnabledChange,
    onReplay,
    onShare,
    onDelete,
  }: DebugRecordingsScreenProps = $props();

  const audio = $derived(status.audio);
  const audioProblem = $derived(audio && audioError(audio.state));
  let audioRequest = $state<'start' | 'stop' | null>(null);
  const audioPending = $derived(audioRequest !== null);
  let audioFailure = $state<string>();
  let switchPending = $state(false);
  let switchFailed = $state(false);
  let selectedName = $state<string | null>(null);

  let selected = $derived(recordings?.find((recording) => recording.name === selectedName) ?? null);
  let startFormat = $derived(
    new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }),
  );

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

  async function changeAudio(mode: AudioMode): Promise<void> {
    if (!onAudioChange) return;
    audioRequest = mode === 'off' ? 'stop' : 'start';
    audioFailure = undefined;
    try {
      await onAudioChange(mode);
    } catch (error) {
      audioFailure =
        error === 'Microphone permission denied' ? m.audio_permission() : m.audio_change_error();
    } finally {
      audioRequest = null;
    }
  }

  const audioModes = [
    { value: 'off', label: m.audio_mode_off() },
    { value: 'auto', label: m.audio_mode_auto() },
    { value: 'on', label: m.audio_mode_on() },
  ] as const;

  function requestEnabledChange(event: Event & { currentTarget: HTMLInputElement }): void {
    let next = event.currentTarget.checked;
    event.currentTarget.checked = enabled;
    void changeEnabled(next);
  }
</script>

<ScreenScaffold
  backHref={resolve('/(developer)/developer')}
  backLabel={m.back_to_developer()}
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
        <Checkbox checked={enabled} disabled={switchPending} onchange={requestEnabledChange} />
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

    {#if audio && onAudioChange}
      <Card>
        <div class="audio-mode">
          <!-- After a failure, the group must select the saved mode again. -->
          {#key audioFailure}
            <InlineChoiceGroup
              name="audio-mode"
              legend={m.audio_switch()}
              legendPosition="beside"
              options={audioModes}
              value={audio.mode}
              disabled={audioPending || switchPending}
              onChange={(mode) => void changeAudio(mode)}
            />
          {/key}
          {#if audioPending}
            <span class="switch-status">
              <span aria-hidden="true" class="i-mdi-loading spinner"></span>
              {audioRequest === 'start'
                ? m.debug_recording_starting()
                : m.debug_recording_stopping()}
            </span>
          {:else if audio.state === 'recording'}
            <span class="recording-badge">
              <span aria-hidden="true" class="i-mdi-record-circle"></span>
              {m.audio_active()} · {formatRecordingSize(audio.bytes)}
            </span>
          {:else if audio.mode === 'auto' && !engineNoiseMeasured}
            <span class="switch-status">{m.audio_not_measured()}</span>
          {:else if audio.mode !== 'off' && !status.activeFile}
            <span class="switch-status">{m.audio_ready()}</span>
          {:else if audio.mode === 'auto' && !audioProblem}
            <span class="switch-status">{m.audio_waiting()}</span>
          {/if}
        </div>
        {#if audioFailure || audioProblem}
          <div class="error audio-error" role="alert">
            <span aria-hidden="true" class="i-mdi-alert-circle-outline"></span>
            <p>{audioFailure ?? audioProblem}</p>
            {#if audioProblem && audio.mode !== 'off'}
              <Button
                variant="secondary"
                disabled={audioPending}
                onclick={() => void changeAudio(audio.mode)}
              >
                {m.audio_retry()}
              </Button>
            {/if}
          </div>
        {:else if audio.state === 'recording' && audio.low}
          <p class="error" role="status">{m.audio_low_detail()}</p>
        {/if}
        <p class="privacy">
          <span aria-hidden="true" class="i-mdi-microphone-outline"></span>
          <span>{m.audio_privacy()}</span>
        </p>
        <p class="privacy">
          <span aria-hidden="true" class="i-mdi-harddisk"></span>
          <span>{m.audio_storage()}</span>
        </p>
      </Card>
    {/if}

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
                    {#if recording.audio?.length}
                      <span class="switch-status">
                        <span aria-hidden="true" class="i-mdi-microphone"></span>
                        {recording.audio.some((name) => name.endsWith('.part')) &&
                        recording.name !== status.activeFile
                          ? m.audio_incomplete()
                          : m.audio_label()}
                      </span>
                    {/if}
                    {#if recording.name === status.activeFile}
                      <span class="recording-badge">
                        <span aria-hidden="true" class="i-mdi-record-circle"></span>
                        {m.debug_recording_active()}
                      </span>
                    {:else}
                      <span class="file-size">{formatRecordingSize(recording.size)}</span>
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
  recording={selected}
  active={selected !== null && selected.name === status.activeFile}
  title={selected ? startFormat.format(selected.startedAt) : ''}
  size={selected ? formatRecordingSize(selected.size) : ''}
  {shareAction}
  onClose={() => (selectedName = null)}
  onStop={() => changeEnabled(false)}
  {onReplay}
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

  .audio-mode {
    display: grid;
    gap: var(--space-1);
    padding: var(--space-2) var(--space-5);
    color: var(--color-text);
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

  .audio-error {
    flex-wrap: wrap;
    align-items: center;
  }

  .audio-error p {
    flex: 1 1 8rem;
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
