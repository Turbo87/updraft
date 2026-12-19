<script lang="ts">
  import type { ManagedFileDetails } from '#lib/client/index.js';
  import type { DataActivation } from '#lib/stores/data-activation.svelte.js';
  import type { DatasetType, DataSource } from './data-source';

  import Button from '#lib/Button.svelte';
  import { formatDataSize } from '#lib/data-size.js';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { isManaged, sourceStatus } from './data-source';

  type Props = {
    type: DatasetType;
    typeLabel: string;
    source: DataSource;
    enabled: boolean;
    activation: Pick<DataActivation, 'hasError' | 'setEnabled' | 'pending'>;
    /** `undefined` while the app reads the details, and `null` after an error. */
    details: ManagedFileDetails | null | undefined;
    onRetryDetails: () => void;
    downloadError: string;
    downloadStatus: string | undefined;
    downloadPending: boolean;
    downloadDisabled: boolean;
    /** `undefined` if the catalog has no file that can replace the installed file. */
    onDownload: (() => void) | undefined;
    onRemove: () => void;
  };

  let {
    type,
    typeLabel,
    source,
    enabled,
    activation,
    details,
    onRetryDetails,
    downloadError,
    downloadStatus,
    downloadPending,
    downloadDisabled,
    onDownload,
    onRemove,
  }: Props = $props();
</script>

<label class="activation">
  <span class="activation-control">
    <input
      type="checkbox"
      role="switch"
      aria-label={m.data_enabled()}
      checked={enabled}
      onchange={(event) => {
        let checked = event.currentTarget.checked;
        event.currentTarget.checked = enabled;
        activation.setEnabled(type, source.sourceName, checked);
      }}
    />
    <span class="activation-check" aria-hidden="true">
      <span class="i-mdi-check-bold"></span>
    </span>
  </span>
  <strong>{m.data_enabled()}</strong>
</label>
{#if activation.hasError(type, source.sourceName)}
  <p class="error" role="alert">{m.data_activation_failed()}</p>
{/if}
{#if isManaged(type)}
  <dl>
    <div>
      <dt>{m.data_source()}</dt>
      <dd>Enroute</dd>
    </div>
    {#if details}
      <div>
        <dt>{m.data_file_size()}</dt>
        <dd>{formatDataSize(details.size)}</dd>
      </div>
      <div>
        <dt>{m.data_downloaded_at()}</dt>
        <dd>
          {new Intl.DateTimeFormat(getLocale(), {
            dateStyle: 'medium',
            timeStyle: 'short',
          }).format(details.modifiedAt)}
        </dd>
      </div>
    {/if}
  </dl>
  {#if details === null}
    <p class="error" role="alert">{m.data_file_details_failed()}</p>
    <Button variant="secondary" onclick={onRetryDetails}>{m.retry()}</Button>
  {:else if !details}<p role="status">{m.data_file_details_loading()}</p>{/if}
{:else}
  <dl>
    <div>
      <dt>{m.data_source()}</dt>
      <dd>{m.data_imported()}</dd>
    </div>
    {#if enabled && source.type === 'active' && ('airspaceCount' in source || 'waypointCount' in source)}
      <div>
        <dt>{typeLabel}</dt>
        <dd>
          {'airspaceCount' in source ? source.airspaceCount : source.waypointCount}
        </dd>
      </div>
    {/if}
  </dl>
{/if}
{#if enabled && source.type === 'unavailable'}
  <p class="error">{sourceStatus(source, type, true)}</p>
{:else if enabled && source.type === 'active' && 'waypointCount' in source && source.warnings.length}
  <ul class="diagnostics">
    {#each source.warnings as warning (warning)}
      <li>
        {warning.line === null
          ? warning.message
          : m.waypoints_warning_line({ line: warning.line, message: warning.message })}
      </li>
    {/each}
  </ul>
{/if}
{#if downloadError}<p class="error" role="alert">{downloadError}</p>{/if}
{#if downloadStatus}<p role="status">{downloadStatus}</p>{/if}
{#if onDownload}
  <Button
    loading={downloadPending}
    disabled={downloadDisabled}
    size="large"
    style="width: 100%; margin-block-end: var(--space-4)"
    onclick={onDownload}
  >
    {source.type === 'unavailable' ? m.data_download_again() : m.data_update()}
  </Button>
{/if}
<Button
  disabled={activation.pending}
  variant="destructive-outline"
  size="large"
  style="width: 100%"
  onclick={onRemove}
>
  {m.data_remove()}
</Button>

<style>
  dl {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-4);
  }
  dt {
    color: var(--color-text-muted);
  }
  dd {
    margin: 0;
    font: 500 17px/1.35 var(--font-ui);
  }
  .diagnostics {
    list-style: disc;
    padding-inline-start: var(--space-5);
    margin-block: var(--space-4);
    overflow-wrap: anywhere;
  }
  .error {
    color: var(--color-error-text);
  }
  .activation {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    margin-block: var(--space-4);
    padding-block: var(--space-4);
    border-block: 1px solid var(--color-separator);
    cursor: pointer;
  }
  .activation strong {
    font: var(--text-row-label);
  }
  .activation-control {
    display: grid;
    width: 28px;
    height: 28px;
    flex-shrink: 0;
  }
  .activation input {
    grid-area: 1 / 1;
    width: 100%;
    height: 100%;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }
  .activation-check {
    grid-area: 1 / 1;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 2px solid var(--color-border-strong);
    border-radius: 3px;
    background: var(--color-card-surface);
    color: var(--color-white);
    pointer-events: none;
  }
  .activation-check > span {
    font-size: 20px;
    opacity: 0;
  }
  .activation input:checked + .activation-check {
    border-color: var(--color-action-primary-surface);
    background: var(--color-action-primary-surface);
  }
  .activation input:checked + .activation-check > span {
    opacity: 1;
  }
  .activation input:focus-visible + .activation-check {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }
  @media (min-width: 545px) {
    dl {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }
</style>
