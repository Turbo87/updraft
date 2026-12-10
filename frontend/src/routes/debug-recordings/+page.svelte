<script lang="ts">
  import type { DebugRecordingFile, DebugRecordingStatus } from '#lib/client/index.js';

  import { onMount } from 'svelte';
  import { beforeNavigate } from '$app/navigation';

  import { getAppContext } from '#lib/app-context.js';
  import DebugRecordingsScreen from '#lib/DebugRecordingsScreen.svelte';
  import { getLocale } from '#lib/paraglide/runtime.js';

  const { client, settings } = getAppContext();
  const shareAction = /Android/.test(navigator.userAgent) ? 'share' : 'showInFolder';

  let status = $state.raw<DebugRecordingStatus>({ activeFile: null, lastError: null });
  let recordings = $state.raw<DebugRecordingFile[]>();
  let listFailed = $state(false);
  let screen: { handleBack(): boolean };

  const locale = $derived(settings.current.locale ?? getLocale());

  beforeNavigate((navigation) => {
    if (navigation.type === 'popstate' && screen.handleBack()) navigation.cancel();
  });

  async function loadRecordings(): Promise<void> {
    try {
      recordings = await client.listDebugRecordings();
      listFailed = false;
    } catch (error) {
      console.warn('Could not list the debug recordings', error);
      listFailed = recordings === undefined;
    }
  }

  // The list follows the status, so the size of the active file can be out of date.
  onMount(() => {
    let subscription = client.subscribeDebugRecordingStatus(
      (next) => {
        status = next;
        void loadRecordings();
      },
      (error) => {
        console.warn('Could not subscribe to the debug recording status', error);
        void loadRecordings();
      },
    );
    return () => {
      void subscription.close().catch((error: unknown) => {
        console.warn('Could not close the debug recording status subscription', error);
      });
    };
  });
</script>

<DebugRecordingsScreen
  bind:this={screen}
  enabled={settings.current.debugRecording}
  {status}
  {recordings}
  {listFailed}
  {shareAction}
  {locale}
  onEnabledChange={(enabled) => client.changeSetting({ type: 'debugRecording', enabled })}
  onShare={(name) => client.shareDebugRecording(name)}
  onDelete={async (name) => {
    await client.deleteDebugRecording(name);
    await loadRecordings();
  }}
/>
