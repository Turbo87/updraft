<script lang="ts">
  import type { LogFile } from '#lib/client/index.js';

  import { onMount } from 'svelte';

  import { getAppContext } from '#lib/app-context.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import LogFilesScreen from './LogFilesScreen.svelte';

  const { client, settings } = getAppContext();
  const android = /Android/.test(navigator.userAgent);

  let files = $state.raw<LogFile[]>();
  let listFailed = $state(false);
  let now = $state(Date.now());
  let request = 0;

  async function loadFiles(): Promise<void> {
    let id = ++request;
    try {
      let list = await client.listLogFiles();
      if (id !== request) return;
      files = list;
      now = Date.now();
      listFailed = false;
    } catch (error) {
      if (id !== request) return;
      console.warn('Could not list the log files', error);
      listFailed = files === undefined;
    }
  }

  // The app can stay in the background until the next day, which has a new file.
  function onvisibilitychange(): void {
    if (document.visibilityState === 'visible') void loadFiles();
  }

  onMount(() => void loadFiles());
</script>

<svelte:document {onvisibilitychange} />

<LogFilesScreen
  {files}
  {listFailed}
  {now}
  {android}
  locale={settings.current.locale ?? getLocale()}
  onShare={(name) => client.shareLogFile(name)}
/>
