<script lang="ts">
  import type { DebugRecordingFile } from '#lib/client/index.js';

  import { getAppContext } from '#lib/app-context.js';
  import DebugRecordingsScreen from '#lib/DebugRecordingsScreen.svelte';
  import { getLocale } from '#lib/paraglide/runtime.js';

  const context = getAppContext();
  const { client, replay, settings } = context;
  const shareAction = /Android/.test(navigator.userAgent) ? 'share' : 'showInFolder';

  const status = $derived(context.debugRecording);
  let recordingAudioIn: string | null = null;
  let request = 0;
  let recordings = $state.raw<DebugRecordingFile[]>();
  let listFailed = $state(false);

  const locale = $derived(settings.current.locale ?? getLocale());

  async function loadRecordings(): Promise<void> {
    let id = ++request;
    try {
      let files = await client.listDebugRecordings();
      if (id !== request) return;
      recordings = files;
      listFailed = false;
    } catch (error) {
      if (id !== request) return;
      console.warn('Could not list the debug recordings', error);
      listFailed = recordings === undefined;
    }
  }

  // Skip per-second progress reports while the same audio segment is open.
  $effect(() => {
    let file = status.audio?.state === 'recording' ? status.activeFile : null;
    if (file && file === recordingAudioIn) return;
    recordingAudioIn = file;
    void loadRecordings();
  });
</script>

<DebugRecordingsScreen
  enabled={settings.current.debugRecording}
  {status}
  {recordings}
  {listFailed}
  {shareAction}
  {locale}
  engineNoiseMeasured={settings.current.microphoneEngineNoise}
  onAudioChange={(mode) => client.setDebugAudio(mode)}
  onEnabledChange={(enabled) => client.changeSetting({ type: 'debugRecording', enabled })}
  onReplay={(name) => void replay.openDebugRecording(name)}
  onShare={(name, includeAudio) => client.shareDebugRecording(name, includeAudio)}
  onDelete={async (name) => {
    try {
      await client.deleteDebugRecording(name);
    } finally {
      await loadRecordings();
    }
  }}
/>
