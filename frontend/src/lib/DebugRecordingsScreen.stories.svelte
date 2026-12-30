<script module lang="ts">
  import type { DebugRecordingFile } from './client/index.js';

  import { fn } from 'storybook/test';

  import preview from '../../.storybook/preview';
  import DebugRecordingsScreen from './DebugRecordingsScreen.svelte';

  const recordings = [
    {
      name: '2026-12-10T08-00-00Z.pcapng.gz',
      startedAt: Date.UTC(2026, 11, 10, 8),
      size: 6_400_000,
    },
    {
      name: '2026-12-09T14-03-27Z.pcapng.gz',
      startedAt: Date.UTC(2026, 11, 9, 14, 3, 27),
      size: 38_200_000,
    },
    {
      name: '2026-12-09T09-47-12Z.pcapng.gz',
      startedAt: Date.UTC(2026, 11, 9, 9, 47, 12),
      size: 12_900_000,
    },
    {
      name: '2026-12-07T13-31-05Z.pcapng.gz',
      startedAt: Date.UTC(2026, 11, 7, 13, 31, 5),
      size: 1_000_000,
    },
  ] satisfies DebugRecordingFile[];

  const { Story } = preview.meta({
    title: 'Screens/Debug recordings',
    component: DebugRecordingsScreen,
    args: {
      enabled: true,
      status: { activeFile: recordings[0].name, lastError: null },
      recordings,
      listFailed: false,
      shareAction: 'share',
      locale: 'en-GB',
      engineNoiseMeasured: true,
      onEnabledChange: fn(async () => {}),
      onReplay: fn(),
      onShare: fn(async () => {}),
      onDelete: fn(async () => {}),
    },
    parameters: {
      layout: 'fullscreen',
      docs: {
        description: {
          component:
            'Use this screen to turn debug recording on and off and to manage the files. The list shows the newest file first. Each row shows the start time in local time and the size. The file that is being written shows Recording instead of its size, because the size can be out of date. A row opens a sheet with the details and the actions. On Android, the sheet shares the file. On desktop, it shows the file in the folder. The sheet can also replay a file. The sheet of the active file offers Stop recording instead, and its Replay action is not available. Show the error that stopped the last recording until the next start.',
        },
      },
    },
  });
</script>

<Story name="Recording" />
<Story name="Off" args={{ enabled: false, status: { activeFile: null, lastError: null } }} />
<Story
  name="Failed"
  args={{
    status: {
      activeFile: null,
      lastError: 'No space left on device (os error 28)',
    },
    recordings: recordings.slice(1),
  }}
/>
<Story name="Desktop" args={{ shareAction: 'showInFolder' }} />
<Story name="Loading" args={{ recordings: undefined }} />
<Story name="Load failure" args={{ recordings: undefined, listFailed: true }} />
<Story
  name="Empty"
  args={{ enabled: false, status: { activeFile: null, lastError: null }, recordings: [] }}
/>

<Story
  name="Waiting for engine noise"
  args={{
    onAudioChange: fn(async () => {}),
    status: {
      activeFile: recordings[0].name,
      lastError: null,
      audio: { mode: 'auto', state: null, frames: 0, bytes: 0, low: false },
    },
  }}
/>

<Story
  name="Microphone"
  args={{
    onAudioChange: fn(async () => {}),
    status: {
      activeFile: recordings[0].name,
      lastError: null,
      audio: {
        mode: 'on',
        state: 'recording',
        frames: 728 * 48_000,
        bytes: 48_000_000,
        low: false,
      },
    },
    recordings: [
      { ...recordings[0], audio: ['1.flac.part'] },
      { ...recordings[1], audio: ['1.flac'] },
    ],
  }}
/>
