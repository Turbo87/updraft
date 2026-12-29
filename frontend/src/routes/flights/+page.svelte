<script lang="ts">
  import type { IgcLogStatus, StoredIgcLog } from '#lib/client/index.js';

  import { onMount } from 'svelte';

  import { getAppContext } from '#lib/app-context.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { queryOnReturn } from '#lib/query-on-return.svelte.js';
  import FlightsScreen from './FlightsScreen.svelte';

  const { client, replay, settings } = getAppContext();
  const android = /Android/.test(navigator.userAgent);
  const internalGps = queryOnReturn(() => client.getInternalGpsStatus());

  let status = $state.raw<IgcLogStatus>({ openLog: null, writeFailed: false, missingKey: null });
  let logs = $state.raw<StoredIgcLog[]>();
  let listFailed = $state(false);
  let request = 0;

  async function loadLogs(): Promise<void> {
    let id = ++request;
    try {
      let stored = await client.listIgcLogs();
      if (id !== request) return;
      logs = stored;
      listFailed = false;
    } catch (error) {
      if (id !== request) return;
      console.warn('Could not list the IGC logs', error);
      listFailed = true;
    }
  }

  onMount(() => {
    // The first status arrives at once. Each update can start, end, or sign a file.
    let subscription = client.subscribeIgcLogStatus(
      (next) => {
        // An old empty list would say that no flight exists directly after the first one.
        if (status.openLog && !next.openLog && logs?.length === 0) logs = undefined;
        status = next;
        void loadLogs();
      },
      (error) => {
        console.warn('Could not subscribe to the status of the IGC log', error);
        void loadLogs();
      },
    );
    return () => {
      void subscription.close().catch((error: unknown) => {
        console.warn('Could not close the subscription to the IGC log', error);
      });
    };
  });
</script>

<FlightsScreen
  {status}
  {logs}
  {listFailed}
  replaying={replay.current !== null}
  locale={settings.current.locale ?? getLocale()}
  {android}
  internalGps={internalGps.current}
  onStop={() => client.stopIgcLog()}
  onReplay={(name) => void replay.openIgcLog(name)}
  onShare={(name) => client.shareIgcLog(name)}
  onDelete={async (name) => {
    // The status does not change. After a failure, the file can also be different or gone.
    try {
      await client.deleteIgcLog(name);
    } finally {
      await loadLogs();
    }
  }}
/>
