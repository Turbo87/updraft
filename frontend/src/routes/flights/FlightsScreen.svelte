<script lang="ts">
  import type { IgcLogStatus, StoredIgcLog } from '#lib/client/index.js';
  import type { InternalGpsStatus } from '#lib/client/internal-gps-status.js';

  import { tick } from 'svelte';
  import { resolve } from '$app/paths';

  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import ConfirmDialog from '#lib/ConfirmDialog.svelte';
  import IconButton from '#lib/IconButton.svelte';
  import InternalGpsNotice from '#lib/InternalGpsNotice.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import LogMenu from './LogMenu.svelte';

  type Props = {
    status: IgcLogStatus;
    /** The finished logs, newest first, or `undefined` while they load. */
    logs: readonly StoredIgcLog[] | undefined;
    /** The last attempt to load the logs failed, so `logs` can be old. */
    listFailed: boolean;
    /** The pilot sees a replay. The real flight cannot change now. */
    replaying: boolean;
    locale: string;
    /**
     * Android has a share sheet and no file manager. An uninstall deletes the logs there, and only
     * there the app signs them.
     */
    android: boolean;
    /** The state of the internal GPS on Android, where only its fixes give a log. */
    internalGps: InternalGpsStatus | null;
    onStop: () => Promise<void>;
    onReplay: (name: string) => void;
    /** Opens the share sheet on Android, or shows the file in the file manager on desktop. */
    onShare: (name: string) => Promise<void>;
    onDelete: (name: string) => Promise<void>;
  };

  let {
    status,
    logs,
    listFailed,
    replaying,
    locale,
    android,
    internalGps,
    onStop,
    onReplay,
    onShare,
    onDelete,
  }: Props = $props();

  const id = $props.id();
  const openLog = $derived(status.openLog);

  // The log can end while a dialog or a request is open. The takeoff identifies the log, so neither
  // applies to the next one.
  let confirmingLog = $state<number>();
  let stoppingLog = $state<number>();
  let stopRequested = $state(false);
  let stopFailed = $state(false);
  /** The name of the log that the app could not share. */
  let failedLog = $state<string>();
  /** The log in the confirmation. A reload of the list does not close the confirmation. */
  let deletingLog = $state.raw<StoredIgcLog>();
  let deletePending = $state(false);
  let deleteFailed = $state(false);
  let layout = $state<HTMLElement>();

  const missingKeyTexts = {
    preparing: m.flights_signing_preparing,
    noInternet: m.flights_signing_no_internet,
    revoked: m.flights_signing_revoked,
    failed: m.flights_signing_failed,
  };

  const confirmOpen = $derived(openLog !== null && openLog.takeoff === confirmingLog);
  const stopping = $derived(openLog !== null && openLog.takeoff === stoppingLog);

  const dateOptions: Intl.DateTimeFormatOptions = {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  };
  const localDate = $derived(new Intl.DateTimeFormat(locale, dateOptions));
  /** A file name has the UTC date. */
  const fileDate = $derived(new Intl.DateTimeFormat(locale, { ...dateOptions, timeZone: 'UTC' }));
  const time = $derived(new Intl.DateTimeFormat(locale, { timeStyle: 'short' }));

  /** Formats seconds, for example as `6:48 h`. */
  function formatDuration(seconds: number): string {
    let minutes = Math.round(seconds / 60);
    return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, '0')} h`;
  }

  function describe({ date, flight }: StoredIgcLog): string {
    if (!flight) return fileDate.format(date);
    return `${localDate.format(flight.takeoff)}, ${time.format(flight.takeoff)}`;
  }

  function openConfirm(): void {
    stopFailed = false;
    confirmingLog = openLog?.takeoff;
  }

  function closeConfirm(): void {
    confirmingLog = undefined;
  }

  async function stop(): Promise<void> {
    stopFailed = false;
    stopRequested = true;
    try {
      await onStop();
      // The status changes later, when the app has written the end or could not write it.
      stoppingLog = confirmingLog;
      closeConfirm();
    } catch {
      stopFailed = true;
    } finally {
      stopRequested = false;
    }
  }

  async function share(name: string): Promise<void> {
    failedLog = undefined;
    try {
      await onShare(name);
    } catch {
      failedLog = name;
    }
  }

  function openDeleteConfirm(log: StoredIgcLog): void {
    deleteFailed = false;
    deletingLog = log;
  }

  async function confirmDelete({ name }: StoredIgcLog): Promise<void> {
    deleteFailed = false;
    deletePending = true;
    try {
      await onDelete(name);
      deletingLog = undefined;
    } catch {
      deleteFailed = true;
      return;
    } finally {
      deletePending = false;
    }
    // The button that opened the menu is gone. The dialog keeps the focus until it is closed.
    await tick();
    layout?.closest('main')?.focus({ preventScroll: true });
  }
</script>

{#snippet error(text: string)}
  <div class="error" role="alert">
    <span aria-hidden="true" class="i-mdi-alert-circle-outline"></span>
    <p>{text}</p>
  </div>
{/snippet}

<ScreenScaffold
  backHref={resolve('/menu')}
  backLabel={m.back_to_main_menu()}
  title={m.flights_heading()}
>
  <InternalGpsNotice {internalGps} consequence={m.flights_internal_gps_only()} />
  <div bind:this={layout} class="layout">
    {#if status.missingKey}
      <div class="missing-key" role="status">
        {#if status.missingKey === 'preparing'}
          <span aria-hidden="true" class="i-mdi-loading spinner"></span>
        {:else}
          <span aria-hidden="true" class="i-mdi-shield-off-outline"></span>
        {/if}
        <p>{missingKeyTexts[status.missingKey]()}</p>
      </div>
    {/if}

    {#if openLog}
      <Card error={status.writeFailed}>
        <section aria-labelledby="{id}-recording" class="open-log">
          <div class="open-summary">
            <div class="open-state">
              <h2 id="{id}-recording" class="recording">
                <span aria-hidden="true" class="i-mdi-record-circle"></span>
                {m.flights_recording()}
              </h2>
              <span class="open-date">{localDate.format(openLog.takeoff)}</span>
            </div>
            <dl class="open-takeoff">
              <dt>{m.flights_takeoff()}</dt>
              <dd>{time.format(openLog.takeoff)}</dd>
            </dl>
          </div>
          {#if status.writeFailed}{@render error(m.flights_write_failed())}{/if}
          <Button
            aria-describedby={replaying ? `${id}-replay` : undefined}
            disabled={replaying}
            loading={stopping}
            size="large"
            style="width: 100%"
            onclick={openConfirm}
          >
            {#if !stopping}
              <span aria-hidden="true" class="i-mdi-stop stop-icon"></span>
            {/if}
            {m.flights_stop()}
          </Button>
          {#if replaying}<p id="{id}-replay" class="hint">{m.flights_stop_replay()}</p>{/if}
        </section>
      </Card>
    {:else if status.writeFailed}
      <Card error>
        <div class="closed-log-error">{@render error(m.flights_write_failed())}</div>
      </Card>
    {/if}

    {#if listFailed}
      <p class="list-state failed" role="alert">{m.flights_load_failed()}</p>
    {:else if !logs}
      <p class="list-state">
        <span aria-hidden="true" class="i-mdi-loading spinner"></span>
        {m.flights_loading()}
      </p>
    {/if}

    {#if logs?.length}
      <Card>
        <ul class="logs">
          {#each logs as log (log.name)}
            {let flight = $derived(describe(log))}
            {let replayLabel = $derived(m.flights_replay({ flight }))}
            <li>
              <div class="log">
                {#if log.flight}
                  <span class="log-date">{localDate.format(log.flight.takeoff)}</span>
                  <dl class="log-times">
                    <div>
                      <dt>
                        <span
                          class="i-mdi-airplane-takeoff icon"
                          role="img"
                          aria-label={m.flights_takeoff()}
                        ></span>
                      </dt>
                      <dd>{time.format(log.flight.takeoff)}</dd>
                    </div>
                    <div>
                      <dt>
                        <span
                          class="i-mdi-timer-outline icon"
                          role="img"
                          aria-label={m.flights_duration()}
                        ></span>
                      </dt>
                      <dd>{formatDuration(log.flight.duration)}</dd>
                    </div>
                    {#if android && log.signed}
                      <div>
                        <dt class="sr-only">{m.flights_signature()}</dt>
                        <dd class="signed">
                          <span
                            class="i-mdi-shield-check-outline icon"
                            role="img"
                            aria-label={m.flights_signed()}
                          ></span>
                        </dd>
                      </div>
                    {/if}
                  </dl>
                {:else}
                  <span class="log-date">{fileDate.format(log.date)}</span>
                  <span class="no-times">{m.flights_no_times()}</span>
                {/if}
                {#if failedLog === log.name}
                  <span class="row-error" role="alert">
                    {android ? m.flights_share_failed() : m.flights_show_in_folder_failed()}
                  </span>
                {/if}
              </div>
              <IconButton
                icon="i-updraft-replay"
                label={replayLabel}
                title={replayLabel}
                onclick={() => onReplay(log.name)}
              />
              <LogMenu
                label={m.flights_more_actions({ flight })}
                {android}
                onShare={() => void share(log.name)}
                onDelete={() => openDeleteConfirm(log)}
              />
            </li>
          {/each}
        </ul>
      </Card>
    {/if}

    {#if logs?.length || openLog}
      <p class="hint">
        {android ? m.flights_never_deleted_android() : m.flights_never_deleted()}
      </p>
    {:else if logs && !listFailed}
      <div class="empty-state">
        <span aria-hidden="true" class="i-mdi-file-document-multiple-outline empty-icon"></span>
        <h2>{m.flights_empty_title()}</h2>
        <p>{m.flights_empty_hint()}</p>
      </div>
    {/if}
  </div>
</ScreenScaffold>

<ConfirmDialog
  bind:open={
    () => confirmOpen,
    (open) => {
      if (!open) closeConfirm();
    }
  }
  cancelLabel={m.cancel()}
  confirmLabel={m.flights_stop()}
  description={m.flights_stop_confirm_hint()}
  error={stopFailed ? m.flights_stop_failed() : undefined}
  pending={stopRequested}
  title={m.flights_stop_confirm_title()}
  onCancel={closeConfirm}
  onConfirm={() => void stop()}
/>

<ConfirmDialog
  bind:open={
    () => deletingLog !== undefined,
    (open) => {
      if (!open) deletingLog = undefined;
    }
  }
  cancelLabel={m.cancel()}
  confirmLabel={m.confirm_delete()}
  description={deletingLog ? m.flights_delete_confirm_hint({ flight: describe(deletingLog) }) : ''}
  error={deleteFailed ? m.flights_delete_failed() : undefined}
  pending={deletePending}
  title={m.flights_delete_confirm_title()}
  onCancel={() => (deletingLog = undefined)}
  onConfirm={() => {
    if (deletingLog) void confirmDelete(deletingLog);
  }}
/>

<style>
  .layout {
    display: grid;
    gap: var(--space-4);
  }

  h2,
  p,
  dl,
  dd {
    margin: 0;
  }

  .missing-key {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding-inline: var(--space-1);
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .missing-key > span {
    flex: 0 0 auto;
    font-size: 1.375rem;
  }

  .open-log {
    display: grid;
    gap: var(--space-4);
    padding: var(--space-4);
  }

  .open-summary {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--space-2) var(--space-4);
    padding-inline: var(--space-1);
  }

  .open-state {
    display: grid;
    align-content: space-between;
    gap: var(--space-1);
  }

  .recording {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    font: var(--text-row-label);
  }

  .recording > span {
    color: var(--color-error-text);
    font-size: 1.25rem;
    animation: recording-pulse 2s ease-in-out infinite;
  }

  .open-date,
  .open-takeoff dt,
  .no-times {
    font: var(--text-row-detail);
  }

  .open-takeoff dd {
    color: var(--color-value-text);
    font: var(--text-value-md);
  }

  .open-date,
  .open-takeoff,
  .log-date,
  .log-times {
    font-variant-numeric: tabular-nums;
  }

  .error {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding-inline: var(--space-1);
    font: var(--text-row-detail);
  }

  .error > span {
    flex: 0 0 auto;
    color: var(--color-error-text);
    font-size: 1.375rem;
  }

  .closed-log-error {
    padding: var(--space-4);
  }

  .stop-icon {
    font-size: 1.5rem;
  }

  .hint {
    padding-inline: var(--space-1);
    color: var(--color-text-muted);
    font: var(--text-caption);
    text-align: center;
  }

  .logs {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .logs li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-5);
  }

  .logs li + li {
    border-block-start: 1px solid var(--color-separator);
  }

  .log {
    display: grid;
    flex: 1 1 0;
    min-width: 0;
  }

  .log-date {
    font: var(--text-row-label);
  }

  .log-times {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--space-3);
    font: var(--text-row-detail);
  }

  .log-times > div {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    white-space: nowrap;
  }

  .log-times dt,
  .signed {
    display: inline-flex;
    color: var(--color-text-muted);
    font-size: 1.125rem;
  }

  .row-error {
    color: var(--color-error-text);
    font: var(--text-caption);
    font-weight: 500;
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

  .spinner {
    animation: flights-spin 900ms linear infinite;
  }

  .empty-state {
    display: flex;
    min-height: 16rem;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-3);
    padding: var(--space-6) var(--space-5);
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

  @keyframes recording-pulse {
    50% {
      opacity: 0.35;
    }
  }

  @keyframes flights-spin {
    to {
      transform: rotate(1turn);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .recording > span,
    .spinner {
      animation: none;
    }
  }
</style>
