<script module lang="ts">
  import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';

  import preview from '../../../.storybook/preview';
  import { replayProfileFixture } from './profile.fixture';
  import ReplayBar from './ReplayBar.svelte';

  const status: ReplayStatus = {
    fileName: 'Flight.igc',
    unixMilliseconds: Date.UTC(2026, 6, 4, 12, 39, 32),
    seek: null,
    playback: 'playing',
    speed: 1,
  };

  const profile = replayProfileFixture();
  const { Story } = preview.meta({
    title: 'Flight View/ReplayBar',
    component: ReplayBar,
    args: {
      status,
      profile,
      onPlayingChange: () => {},
      onStep: () => {},
      onSpeedChange: () => {},
      onSeek: () => {},
      altitudeUnit: 'm',
      hasEngine: true,
      removedEngineRuns: [],
      onStop: () => {},
      onCoverChange: () => {},
    },
  });
</script>

<Story name="Playing" />
<Story name="Fast" args={{ status: { ...status, speed: 50 } }} />
<Story
  name="Seeking"
  args={{ status: { ...status, seek: { target: profile.start + 60 * 60_000, percent: 60 } } }}
/>
<Story name="Aircraft without an engine" args={{ hasEngine: false }} />
<Story name="Paused" args={{ status: { ...status, playback: 'paused' } }} />
<Story
  name="End of file"
  args={{ status: { ...status, unixMilliseconds: profile.end, playback: 'ended' } }}
/>
<Story
  name="No position yet"
  args={{
    status: { ...status, unixMilliseconds: profile.start + 5 * 60_000 },
    profile: replayProfileFixture({ start: profile.start - 10 * 60_000 }),
  }}
/>
