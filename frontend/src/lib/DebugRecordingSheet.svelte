<script lang="ts">
  import type { DebugRecordingFile } from './client/index.js';

  import Button from './Button.svelte';
  import ConfirmDialog from './ConfirmDialog.svelte';
  import { m } from './paraglide/messages.js';
  import SheetDialog from './SheetDialog.svelte';

  type DebugRecordingSheetProps = {
    recording: DebugRecordingFile | null;
    active: boolean;
    title: string;
    size: string;
    shareAction: 'share' | 'showInFolder';
    onClose: () => void;
    onStop: () => Promise<void>;
    onReplay: (name: string) => void;
    onShare: (name: string, includeAudio: boolean) => Promise<void>;
    onDelete: (name: string) => Promise<void>;
  };

  let {
    recording,
    active,
    title,
    size,
    shareAction,
    onClose,
    onStop,
    onReplay,
    onShare,
    onDelete,
  }: DebugRecordingSheetProps = $props();

  let sharing = $state<'data' | 'audio'>();
  let sharePending = $derived(sharing !== undefined);
  let hasAudio = $derived(Boolean(recording?.audio?.length));
  let stopPending = $state(false);
  let deletePending = $state(false);
  let confirmOpen = $state(false);
  let shareFailed = $state(false);
  let deleteFailed = $state(false);

  let open = $derived(recording !== null);
  let showInFolder = $derived(shareAction === 'showInFolder');

  function close(): void {
    if (deletePending) return;
    shareFailed = false;
    onClose();
  }

  async function share(name: string, selection: 'data' | 'audio'): Promise<void> {
    shareFailed = false;
    sharing = selection;
    try {
      await onShare(name, selection === 'audio');
    } catch {
      shareFailed = true;
    } finally {
      sharing = undefined;
    }
  }

  function replay(name: string): void {
    close();
    onReplay(name);
  }

  async function stop(): Promise<void> {
    stopPending = true;
    try {
      await onStop();
    } finally {
      stopPending = false;
    }
  }

  function openConfirm(): void {
    deleteFailed = false;
    confirmOpen = true;
  }

  async function confirmDelete(name: string): Promise<void> {
    deleteFailed = false;
    deletePending = true;
    try {
      await onDelete(name);
      confirmOpen = false;
      deletePending = false;
      close();
    } catch {
      deletePending = false;
      deleteFailed = true;
    }
  }
</script>

<SheetDialog {open} {title} layout="adaptive" onClose={close}>
  {#if recording}
    <div class="body">
      <dl class="details">
        <div>
          <dt>{m.debug_recording_size()}</dt>
          <dd class="numeric">{size}</dd>
        </div>
        <div>
          <dt>{m.debug_recording_file()}</dt>
          <dd class="file-name">{recording.name}</dd>
        </div>
      </dl>

      {#if active}
        <div class="active-note">
          <span aria-hidden="true" class="i-mdi-record-circle"></span>
          <p>
            {showInFolder
              ? m.debug_recording_active_folder_note()
              : m.debug_recording_active_share_note()}
          </p>
        </div>
      {/if}

      {#if shareFailed}
        <p class="error" role="alert">
          {showInFolder
            ? m.debug_recording_show_in_folder_error()
            : m.debug_recording_share_error()}
        </p>
      {/if}

      <div class={['actions', { 'two-columns': hasAudio && !showInFolder }]}>
        {#if active}
          <Button
            loading={stopPending}
            style="width: 100%"
            variant="primary"
            onclick={() => void stop()}
          >
            {#if !stopPending}
              <span aria-hidden="true" class="i-mdi-stop-circle-outline action-icon"></span>
            {/if}
            {m.debug_recording_stop()}
          </Button>
          <div>
            <Button
              disabled
              aria-describedby="replay-unavailable"
              style="width: 100%"
              variant="secondary"
            >
              <span aria-hidden="true" class="i-updraft-replay action-icon"></span>
              {m.replay()}
            </Button>
            <p id="replay-unavailable" class="hint">{m.debug_recording_replay_unavailable()}</p>
          </div>
        {:else}
          <Button
            disabled={sharePending}
            loading={sharing === 'data'}
            style="width: 100%"
            variant="primary"
            onclick={() => void share(recording.name, 'data')}
          >
            {#if sharing !== 'data'}
              <span
                aria-hidden="true"
                class={[
                  showInFolder ? 'i-mdi-folder-open-outline' : 'i-mdi-share-variant',
                  'action-icon',
                ]}
              ></span>
            {/if}
            {showInFolder
              ? m.debug_recording_show_in_folder()
              : hasAudio
                ? m.audio_share_data()
                : m.debug_recording_share()}
          </Button>
          {#if hasAudio && !showInFolder}
            <Button
              disabled={sharePending}
              loading={sharing === 'audio'}
              variant="secondary"
              style="width: 100%"
              onclick={() => void share(recording.name, 'audio')}
            >
              {m.audio_share_all()}
            </Button>
          {/if}
          <Button
            disabled={sharePending}
            style="width: 100%"
            variant="secondary"
            onclick={() => replay(recording.name)}
          >
            <span aria-hidden="true" class="i-updraft-replay action-icon"></span>
            {m.replay()}
          </Button>
          <Button
            disabled={sharePending}
            style="width: 100%"
            variant="destructive-outline"
            onclick={openConfirm}
          >
            <span aria-hidden="true" class="i-mdi-delete-outline action-icon"></span>
            {m.confirm_delete()}
          </Button>
        {/if}
      </div>
    </div>
  {/if}
</SheetDialog>

<ConfirmDialog
  bind:open={confirmOpen}
  cancelLabel={m.cancel()}
  confirmLabel={m.confirm_delete()}
  description={hasAudio ? m.audio_delete_group() : m.debug_recording_delete_description()}
  error={deleteFailed
    ? hasAudio
      ? m.audio_delete_error()
      : m.debug_recording_delete_error()
    : undefined}
  pending={deletePending}
  title={m.debug_recording_delete_title()}
  onCancel={() => (confirmOpen = false)}
  onConfirm={() => {
    if (recording) void confirmDelete(recording.name);
  }}
/>

<style>
  .body {
    display: grid;
    gap: var(--space-4);
  }

  .details {
    display: grid;
    margin: 0;
    border-radius: var(--radius-control);
    background: var(--color-screen-surface-sunken);
  }

  .details > div {
    display: flex;
    align-items: baseline;
    gap: var(--space-4);
    padding: var(--space-3) var(--space-4);
  }

  .details > div + div {
    border-block-start: 1px solid var(--color-separator);
  }

  dt {
    flex: 0 0 auto;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  dd {
    min-width: 0;
    margin: 0 0 0 auto;
    font: var(--text-row-detail);
    text-align: end;
  }

  dd.numeric {
    color: var(--color-value-text);
    font: var(--text-row-value);
    font-variant-numeric: tabular-nums;
  }

  dd.file-name {
    color: var(--color-text-muted);
    font: var(--text-caption);
    overflow-wrap: anywhere;
  }

  .active-note {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-control);
    background: var(--color-normal-surface);
    color: var(--color-normal-text);
    font: var(--text-body);
    font-weight: 500;
  }

  .active-note > span {
    color: var(--color-error-text);
    flex: 0 0 auto;
    margin-block-start: 0.25rem;
    font-size: 1.125rem;
  }

  .active-note p,
  .error {
    margin: 0;
  }

  .error {
    color: var(--color-error-text);
    font: var(--text-body);
    font-weight: 500;
  }

  .actions {
    display: grid;
    gap: var(--space-3);
  }

  .hint {
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
    font: var(--text-caption);
    text-align: center;
  }

  .action-icon {
    font-size: 1.25rem;
  }

  @media (orientation: landscape) and (min-width: 36rem) {
    .actions {
      grid-template-columns: repeat(auto-fit, minmax(0, 1fr));
    }

    /* The labels of four buttons do not fit in one row. */
    .actions.two-columns {
      grid-template-columns: repeat(2, 1fr);
    }
  }
</style>
