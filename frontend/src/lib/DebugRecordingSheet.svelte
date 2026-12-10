<script lang="ts">
  import type { DebugRecordingFile } from './client/index.js';

  import { Dialog } from 'bits-ui';

  import Button from './Button.svelte';
  import ConfirmDialog from './ConfirmDialog.svelte';
  import { m } from './paraglide/messages.js';

  type DebugRecordingSheetProps = {
    recording: DebugRecordingFile | null;
    active: boolean;
    title: string;
    size: string;
    shareAction: 'share' | 'showInFolder';
    onClose: () => void;
    onStop: () => Promise<void>;
    onShare: (name: string) => Promise<void>;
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
    onShare,
    onDelete,
  }: DebugRecordingSheetProps = $props();

  let sharePending = $state(false);
  let stopPending = $state(false);
  let deletePending = $state(false);
  let confirmOpen = $state(false);
  let shareFailed = $state(false);
  let deleteFailed = $state(false);

  let open = $derived(recording !== null);
  let showInFolder = $derived(shareAction === 'showInFolder');

  /** Closes the topmost overlay. Returns `false` when nothing was open. */
  export function handleBack(): boolean {
    if (confirmOpen) {
      if (!deletePending) confirmOpen = false;
      return true;
    }
    if (open) {
      close();
      return true;
    }
    return false;
  }

  function close(): void {
    if (deletePending) return;
    shareFailed = false;
    onClose();
  }

  async function share(name: string): Promise<void> {
    shareFailed = false;
    sharePending = true;
    try {
      await onShare(name);
    } catch {
      shareFailed = true;
    } finally {
      sharePending = false;
    }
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

<Dialog.Root
  {open}
  onOpenChange={(next) => {
    if (!next) close();
  }}
>
  <Dialog.Portal>
    <Dialog.Overlay class="debug-recording-sheet-overlay" />
    <Dialog.Content class="debug-recording-sheet-content">
      {#if recording}
        <div class="header">
          <div class="heading">
            <Dialog.Title class="debug-recording-sheet-title" level={2}>{title}</Dialog.Title>
          </div>
          <Dialog.Close class="debug-recording-sheet-close" aria-label={m.data_close()}>
            <span aria-hidden="true" class="i-mdi-close"></span>
          </Dialog.Close>
        </div>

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

        <div class="actions">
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
          {:else}
            <Button
              loading={sharePending}
              style="width: 100%"
              variant="primary"
              onclick={() => void share(recording.name)}
            >
              {#if !sharePending}
                <span
                  aria-hidden="true"
                  class={[
                    showInFolder ? 'i-mdi-folder-open-outline' : 'i-mdi-share-variant',
                    'action-icon',
                  ]}
                ></span>
              {/if}
              {showInFolder ? m.debug_recording_show_in_folder() : m.debug_recording_share()}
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
      {/if}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

<ConfirmDialog
  bind:open={confirmOpen}
  cancelLabel={m.cancel()}
  confirmLabel={m.confirm_delete()}
  description={m.debug_recording_delete_description()}
  error={deleteFailed ? m.debug_recording_delete_error() : undefined}
  pending={deletePending}
  title={m.debug_recording_delete_title()}
  onCancel={() => (confirmOpen = false)}
  onConfirm={() => {
    if (recording) void confirmDelete(recording.name);
  }}
/>

<style>
  :global(.debug-recording-sheet-overlay) {
    position: fixed;
    z-index: 90;
    inset: 0;
    background: var(--color-scrim);
  }

  :global(.debug-recording-sheet-content) {
    position: fixed;
    z-index: 91;
    right: 0;
    bottom: 0;
    left: 0;
    display: grid;
    gap: var(--space-4);
    box-sizing: border-box;
    width: min(100%, 34rem);
    max-height: calc(100dvh - var(--safe-area-top) - var(--space-4));
    margin-inline: auto;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding-block: var(--space-4) calc(var(--space-5) + var(--safe-area-bottom));
    padding-inline: calc(var(--space-5) + var(--safe-area-left))
      calc(var(--space-5) + var(--safe-area-right));
    border-radius: var(--radius-sheet) var(--radius-sheet) 0 0;
    background: var(--color-card-surface);
    box-shadow: var(--shadow-modal);
    color: var(--color-text);
  }

  :global(.debug-recording-sheet-title) {
    margin: 0;
    font: var(--text-screen-title);
    font-variant-numeric: tabular-nums;
  }

  :global(.debug-recording-sheet-close) {
    display: inline-flex;
    flex: 0 0 auto;
    align-items: center;
    justify-content: center;
    width: var(--target-min);
    height: var(--target-min);
    margin: calc(-1 * var(--space-2)) calc(-1 * var(--space-2)) 0 0;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    font-size: 1.5rem;
    cursor: pointer;
  }

  :global(.debug-recording-sheet-close:active) {
    background: var(--color-control-surface-pressed);
  }

  :global(.debug-recording-sheet-close:focus-visible) {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .header {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
  }

  .heading {
    min-width: 0;
    flex: 1 1 auto;
    padding-block-start: var(--space-1);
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

  .action-icon {
    font-size: 1.25rem;
  }

  @media (orientation: landscape) and (min-width: 36rem) {
    .actions {
      grid-template-columns: repeat(auto-fit, minmax(0, 1fr));
    }
  }

  /* Wide and tall windows show the sheet as a centered dialog. */
  @media (min-width: 48rem) and (min-height: 36rem) {
    :global(.debug-recording-sheet-content) {
      top: 50%;
      bottom: auto;
      width: min(calc(100% - 2 * var(--space-5)), 30rem);
      padding: var(--space-6);
      border-radius: var(--radius-dialog);
      translate: 0 -50%;
    }
  }
</style>
