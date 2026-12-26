<!--
@component
The page with one row for each log file. A tap on a row shares the file.
-->
<script lang="ts">
  import type { LogFile } from '#lib/client/index.js';

  import { resolve } from '$app/paths';

  import Card from '#lib/Card.svelte';
  import { formatRecordingSize } from '#lib/data-size.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';

  type Props = {
    /** The log files, newest first, or `undefined` while they load. */
    files: readonly LogFile[] | undefined;
    /** The app could not load the list, and `files` is `undefined`. */
    listFailed: boolean;
    /** The current time in Unix milliseconds. It selects the files of today and yesterday. */
    now: number;
    /** Android has a share sheet and no file manager. */
    android: boolean;
    locale: string;
    /** Opens the share sheet on Android, or shows the file in the file manager on desktop. */
    onShare: (name: string) => Promise<void>;
  };

  let { files, listFailed, now, android, locale, onShare }: Props = $props();

  const DAY = 24 * 60 * 60 * 1000;

  /** The name of the file that the app shares now. */
  let sharing = $state<string>();
  /** The name of the file that the app could not share. */
  let failed = $state<string>();

  // The files follow the UTC day, so their dates are in UTC.
  const weekday = $derived(new Intl.DateTimeFormat(locale, { weekday: 'long', timeZone: 'UTC' }));
  const dayAndMonth = $derived(
    new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short', timeZone: 'UTC' }),
  );
  const localTime = $derived(new Intl.DateTimeFormat(locale, { timeStyle: 'short' }));

  function dayName(date: number): string {
    let age = Math.floor(now / DAY) - date / DAY;
    if (age === 0) return m.log_files_today();
    if (age === 1) return m.log_files_yesterday();
    return weekday.format(date);
  }

  async function share(name: string): Promise<void> {
    if (sharing) return;
    failed = undefined;
    sharing = name;
    try {
      await onShare(name);
    } catch {
      failed = name;
    } finally {
      sharing = undefined;
    }
  }
</script>

<ScreenScaffold
  backHref={resolve('/(developer)/developer')}
  backLabel={m.back_to_developer()}
  title={m.log_files_heading()}
>
  {#if listFailed}
    <p class="list-state failed" role="alert">{m.log_files_load_failed()}</p>
  {:else if !files}
    <p class="list-state">
      <span aria-hidden="true" class="i-mdi-loading spinner"></span>
      {m.log_files_loading()}
    </p>
  {:else if files.length === 0}
    <div class="empty-state">
      <span aria-hidden="true" class="i-mdi-text-box-outline empty-icon"></span>
      <h2>{m.log_files_empty_title()}</h2>
      <p>{m.log_files_empty_hint()}</p>
    </div>
  {:else}
    <Card>
      <ul>
        {#each files as { name, date, size } (name)}
          <li>
            <button
              type="button"
              aria-busy={sharing === name || undefined}
              onclick={() => void share(name)}
            >
              <span class="day">
                <span class="sr-only">
                  {android ? m.log_files_share() : m.log_files_show_in_folder()}
                </span>
                <span class="label">{dayName(date)}</span>
                <span class="date">{dayAndMonth.format(date)}</span>
              </span>
              <span class="size">{formatRecordingSize(size)}</span>
              {#if sharing === name}
                <span aria-hidden="true" class="i-mdi-loading icon spinner"></span>
              {:else if android}
                <span aria-hidden="true" class="i-mdi-share-variant icon"></span>
              {:else}
                <span aria-hidden="true" class="i-mdi-folder-open-outline icon"></span>
              {/if}
            </button>
            {#if failed === name}
              <div class="error" role="alert">
                <span aria-hidden="true" class="i-mdi-alert-circle-outline"></span>
                <p>
                  {android ? m.log_files_share_failed() : m.log_files_show_in_folder_failed()}
                </p>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    </Card>
    <p class="hint">{m.log_files_new_file_hint({ time: localTime.format(files[0].date) })}</p>
  {/if}
</ScreenScaffold>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li + li {
    border-block-start: 1px solid var(--color-separator);
  }

  h2,
  p {
    margin: 0;
  }

  button {
    /* Without this, the hidden text of the lower rows makes the whole document scroll. */
    position: relative;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-4);
    width: 100%;
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-5);
    border: 0;
    background: transparent;
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
    transition: background-color var(--duration-fast) var(--ease-standard);
  }

  button:active,
  button[aria-busy] {
    background: var(--color-control-surface-pressed);
  }

  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .day {
    display: grid;
    flex: 1 1 0;
    min-width: 0;
  }

  .label {
    font: var(--text-row-label);
  }

  .date {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .size {
    flex: 0 0 auto;
    color: var(--color-value-text);
    font: var(--text-row-value);
    font-variant-numeric: tabular-nums;
  }

  .icon {
    flex: 0 0 auto;
    font-size: 1.5rem;
    line-height: 1;
  }

  .spinner {
    animation: log-files-spin 900ms linear infinite;
  }

  .error {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding: 0 var(--space-5) var(--space-3);
    color: var(--color-error-text);
    font: var(--text-row-detail);
  }

  .error > span {
    flex: 0 0 auto;
    margin-block-start: 0.0625rem;
    font-size: 1.25rem;
    line-height: 1;
  }

  .hint {
    margin-block-start: var(--space-3);
    padding-inline: var(--space-1);
    color: var(--color-text-muted);
    font: var(--text-caption);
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

  @keyframes log-files-spin {
    to {
      transform: rotate(1turn);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    button {
      transition: none;
    }

    .spinner {
      animation: none;
    }
  }
</style>
