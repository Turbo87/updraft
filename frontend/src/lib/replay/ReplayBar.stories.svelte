<script module lang="ts">
  import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';

  import { defineMeta } from '@storybook/sveltekit';

  import ReplayBar from './ReplayBar.svelte';

  const status: ReplayStatus = {
    fileName: 'Flight.igc',
    unixMilliseconds: Date.UTC(2026, 6, 4, 12, 39, 32),
    playback: 'playing',
    speed: 1,
  };

  const { Story } = defineMeta({
    title: 'Flight View/ReplayBar',
    component: ReplayBar,
    args: {
      status,
      onPlayingChange: () => {},
      onStep: () => {},
      onSpeedChange: () => {},
      onStop: () => {},
      onCoverChange: () => {},
    },
  });
</script>

<Story name="Playing" />
<Story name="Fast" args={{ status: { ...status, speed: 50 } }} />
<Story name="Paused" args={{ status: { ...status, playback: 'paused' } }} />
<Story name="End of file" args={{ status: { ...status, playback: 'ended' } }} />
