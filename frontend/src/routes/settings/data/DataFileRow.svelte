<script lang="ts">
  import type { HTMLLiAttributes } from 'svelte/elements';
  import type { EnrouteDownloadStatus, ManagedFileDetails } from '#lib/client/index.js';
  import type { CatalogEntry, DatasetType, DataSource } from './data-source';

  import { formatDataSize } from '#lib/data-size.js';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import StatusPill from '#lib/StatusPill.svelte';
  import { isManaged, sourceStatus } from './data-source';

  type Props = HTMLLiAttributes & {
    type: DatasetType;
    icon: string;
    name: string;
    /** `undefined` for a file that is not on the device yet. */
    source: DataSource | undefined;
    enabled: boolean;
    activationFailed: boolean;
    /** `undefined` while the app reads the details, and `null` after an error. */
    details: ManagedFileDetails | null | undefined;
    download: EnrouteDownloadStatus | undefined;
    downloadStatus: string | undefined;
    /** The newer version in the catalog. */
    update: CatalogEntry | undefined;
    updateDisabled: boolean;
    disabled: boolean;
    onOpen: (button: HTMLButtonElement) => void;
    /** Retries a failed download, or cancels another one. */
    onDownloadAction: (download: EnrouteDownloadStatus) => void;
    onUpdate: (update: CatalogEntry) => void;
  };

  let {
    type,
    icon,
    name,
    source,
    enabled,
    activationFailed,
    details,
    download,
    downloadStatus,
    update,
    updateDisabled,
    disabled,
    onOpen,
    onDownloadAction,
    onUpdate,
    class: className,
    ...rest
  }: Props = $props();
</script>

<li
  {...rest}
  class={[
    {
      disabled: !!source && !enabled,
      unavailable: source?.type === 'unavailable' && enabled,
      'download-failed': download?.type === 'failed',
    },
    className,
  ]}
>
  {#snippet description()}
    <span aria-hidden="true" class={[icon, 'type-icon']}></span>
    <span class="description">
      <span class="name">
        <span class="filename">{name}</span>
        {#if source && !enabled}<StatusPill label={m.data_disabled()} />{/if}
      </span>
      {#if source && isManaged(type)}
        <span class={['metadata', 'installed-metadata', { error: details === null }]}>
          {#if details}
            {let date = $derived(
              new Intl.DateTimeFormat(getLocale(), {
                dateStyle: 'medium',
              }).format(details.modifiedAt),
            )}
            <time
              datetime={new Date(details.modifiedAt).toISOString()}
              title={m.data_downloaded_at()}
              aria-label={`${m.data_downloaded_at()}: ${date}`}
            >
              {date}
            </time>
            · {formatDataSize(details.size)}
          {:else if details === null}
            {m.data_file_details_failed()}
          {:else}{m.data_file_details_loading()}{/if}
        </span>
        {#if enabled && source.type === 'unavailable'}
          <span class="download-status error">{m.data_load_failed()}</span>
        {/if}
      {:else if source}
        {let summary = $derived(sourceStatus(source, type, enabled))}
        {#if summary}<span class="metadata">{summary}</span>{/if}
      {/if}
      {#if download}
        <span class={['download-status', { active: download.type === 'downloading' }]}>
          {downloadStatus}
        </span>
        {#if download.type === 'downloading'}
          <progress value={download.downloaded} max={download.total} aria-label={name}></progress>
        {/if}
      {:else if update}
        <span class="download-status update-available">
          {m.data_update_available()} · {new Intl.DateTimeFormat(getLocale(), {
            dateStyle: 'medium',
            timeZone: 'UTC',
          }).format(new Date(update.publicationDate))} · {formatDataSize(update.size)}
        </span>
      {/if}
      {#if activationFailed}<span class="error">
          {m.data_activation_failed()}
        </span>{/if}
    </span>
  {/snippet}
  {#if source}
    <button class="file-row" {disabled} onclick={(event) => onOpen(event.currentTarget)}>
      {@render description()}
      {#if !download && !update}<span aria-hidden="true" class="i-mdi-chevron-right type-icon"
        ></span>{/if}
    </button>
  {:else}
    <div class="file-row">{@render description()}</div>
  {/if}
  {#if download}
    <span class="download-action">
      <IconButton
        icon={download.type === 'failed' ? 'i-mdi-refresh' : 'i-mdi-close'}
        label={download.type === 'failed'
          ? m.data_retry_download({ name })
          : m.data_cancel_download({ name })}
        onclick={() => onDownloadAction(download)}
      />
    </span>
  {:else if update}
    <span class="download-action">
      <IconButton
        icon="i-mdi-download"
        label={m.data_update_file({ name })}
        disabled={updateDisabled}
        onclick={() => onUpdate(update)}
      />
    </span>
  {/if}
</li>

<style>
  .file-row {
    min-width: 0;
    width: 100%;
    border: 0;
    background: transparent;
    color: inherit;
    text-align: start;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: var(--space-5);
    min-height: var(--target-min);
    padding-block: 10px;
    padding-inline: calc(var(--space-6) + var(--card-safe-area-start))
      calc(var(--space-5) + var(--card-safe-area-end));
  }
  li {
    display: flex;
    align-items: center;
  }
  div.file-row {
    cursor: default;
  }
  .download-action {
    padding-inline-end: calc(var(--space-5) + var(--card-safe-area-end));
  }
  .download-status {
    display: block;
    color: var(--color-text-muted);
    font: 500 15px/1.4 var(--font-ui);
  }
  .update-available {
    color: var(--color-text);
  }
  .download-status.active {
    color: var(--color-action-primary-surface);
  }
  .download-failed .download-status,
  .download-failed .type-icon {
    color: var(--color-error-text);
  }
  progress {
    width: 100%;
    height: 6px;
    appearance: none;
    border: 0;
    border-radius: 3px;
    overflow: hidden;
    background: var(--color-separator);
  }
  progress::-webkit-progress-bar {
    background: var(--color-separator);
  }
  progress::-webkit-progress-value {
    background: var(--color-action-primary-surface);
  }
  progress::-moz-progress-bar {
    background: var(--color-action-primary-surface);
  }
  li:not(:first-child) {
    border-block-start: 1px solid var(--color-separator);
  }
  .type-icon {
    flex: 0 0 auto;
    font-size: 24px;
    color: var(--color-text-muted);
  }
  .description {
    min-width: 0;
    flex: 1;
  }
  .name {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    --status-pill-font-size: 13px;
  }
  .filename {
    overflow-wrap: anywhere;
    font: var(--text-row-label);
  }
  .metadata {
    display: block;
    color: var(--color-text-muted);
    font: 400 15px/1.4 var(--font-ui);
  }
  .disabled .filename {
    color: var(--color-text-muted);
  }
  .disabled .type-icon {
    color: var(--color-text-faint);
  }
  .unavailable .type-icon,
  .unavailable .metadata:not(.installed-metadata) {
    color: var(--color-error-text);
  }
  button.file-row:active {
    background: var(--color-control-surface-raised-pressed);
  }
  .file-row:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }
  .error {
    color: var(--color-error-text);
  }
</style>
